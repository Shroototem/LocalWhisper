//! LocalWhisper: the GPU programs, compressed from 44 MB to 4 MB.

use lzma_rust2::LzmaReader;
use std::collections::HashMap;
use std::ffi::{c_char, c_void, CStr};
use std::io::Read;
use std::ops::Range;
use std::sync::Mutex;

/// Written by build.rs.
static PACKED: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/shaders.lzma"));

struct Shaders {
    data: Vec<u8>,
    places: HashMap<String, Range<usize>>,
}

static UNPACKED: Mutex<Option<Shaders>> = Mutex::new(None);

fn unpack() -> Option<Shaders> {
    // The header has the settings in 5 bytes and then the size.
    let size = u64::from_le_bytes(PACKED[5..13].try_into().unwrap());
    let mut data = vec![0; size as usize];
    LzmaReader::new_mem_limit(PACKED, u32::MAX, None)
        .and_then(|mut packed| packed.read_exact(&mut data))
        .ok()?;
    // A line with name and size per shader, an empty line, then the shaders in that order: first
    // byte of every 4-byte word, then every second byte, and so on. See build.rs.
    let start = data.windows(2).position(|w| w == b"\n\n")? + 2;
    let quarter = (data.len() - start) / 4;
    let shuffled = data.split_off(start);
    data.resize(start + quarter * 4, 0);
    for (i, word) in data[start..].chunks_exact_mut(4).enumerate() {
        for (b, byte) in word.iter_mut().enumerate() {
            *byte = shuffled[b * quarter + i];
        }
    }
    drop(shuffled);
    let mut places = HashMap::new();
    let mut at = start;
    for line in std::str::from_utf8(&data[..start]).ok()?.lines() {
        if let Some((name, size)) = line.split_once(' ') {
            let size: usize = size.parse().ok()?;
            places.insert(name.to_string(), at..at + size);
            at += size;
        }
    }
    Some(Shaders { data, places })
}

/// Copy one shader to `out`. Called by ggml-vulkan.cpp, from several threads.
///
/// # Safety
/// `name` must be a C string and `out` must have room for `size` bytes.
#[no_mangle]
pub unsafe extern "C" fn localwhisper_shader(
    name: *const c_char,
    out: *mut c_void,
    size: usize,
) -> bool {
    let name = CStr::from_ptr(name).to_string_lossy();
    let mut unpacked = UNPACKED.lock().unwrap();
    if unpacked.is_none() {
        *unpacked = unpack();
    }
    let Some(shaders) = &*unpacked else {
        return false;
    };
    match shaders.places.get(&*name) {
        Some(place) if place.len() == size => {
            let bytes = &shaders.data[place.clone()];
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), out.cast(), size);
            true
        }
        _ => false,
    }
}

/// Give the memory back. The next use unpacks them again, which takes about 200 ms.
pub fn free() {
    *UNPACKED.lock().unwrap() = None;
}
