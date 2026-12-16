//! WhisperSTT: the GPU programs, compressed from 44 MB to about 6 MB.

use std::collections::HashMap;
use std::ffi::{c_char, c_void, CStr};
use std::ops::Range;
use std::sync::Mutex;

/// Written by `pack_shaders` in build.rs.
static PACKED: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/shaders.zst"));

struct Shaders {
    data: Vec<u8>,
    places: HashMap<String, Range<usize>>,
}

static UNPACKED: Mutex<Option<Shaders>> = Mutex::new(None);

fn unpack() -> Option<Shaders> {
    let data = zstd::bulk::Decompressor::new()
        .and_then(|mut d| {
            d.window_log_max(27)?;
            let size = u32::from_le_bytes(PACKED[..4].try_into().unwrap());
            d.decompress(&PACKED[4..], size as usize)
        })
        .ok()?;
    // A line with name and size per shader, an empty line, then the shaders in that order.
    let start = data.windows(2).position(|w| w == b"\n\n")? + 2;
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
pub unsafe extern "C" fn whisperstt_shader(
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

/// Give the memory back. The next use unpacks them again, which takes about 50 ms.
pub fn free() {
    *UNPACKED.lock().unwrap() = None;
}
