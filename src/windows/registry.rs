//! Values of this user in the Windows registry.

use anyhow::{Result, ensure};
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
use windows::Win32::System::Registry::{
    HKEY_CURRENT_USER, REG_SZ, RRF_RT_ANY, RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW,
};
use windows::core::HSTRING;

fn bytes(key: &str, name: &str) -> Option<Vec<u8>> {
    let (key, name) = (HSTRING::from(key), HSTRING::from(name));
    let mut size = 1 << 12;
    let mut data = vec![0; size as usize];
    // SAFETY: the buffer is as long as `size` says.
    let result = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            &key,
            &name,
            RRF_RT_ANY,
            None,
            Some(data.as_mut_ptr().cast()),
            Some(&mut size),
        )
    };
    data.truncate(size as usize);
    (result == ERROR_SUCCESS).then_some(data)
}

/// The first four bytes, which is all there is of a number.
pub fn number(key: &str, name: &str) -> Option<u32> {
    bytes(key, name)?
        .first_chunk()
        .map(|b| u32::from_le_bytes(*b))
}

pub fn text(key: &str, name: &str) -> Option<String> {
    let bytes = bytes(key, name)?;
    let units: Vec<u16> = bytes
        .as_chunks()
        .0
        .iter()
        .map(|b| u16::from_le_bytes(*b))
        .take_while(|unit| *unit != 0)
        .collect();
    String::from_utf16(&units).ok()
}

pub fn set_text(key: &str, name: &str, text: &str) -> Result<()> {
    let units: Vec<u16> = text.encode_utf16().chain([0]).collect();
    // SAFETY: the pointer is valid for the given size.
    let result = unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            &HSTRING::from(key),
            &HSTRING::from(name),
            REG_SZ.0,
            Some(units.as_ptr().cast()),
            size_of_val(&units[..]) as u32,
        )
    };
    Ok(result.ok()?)
}

pub fn delete(key: &str, name: &str) -> Result<()> {
    // SAFETY: the names live until the call returns.
    let result =
        unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(key), &HSTRING::from(name)) };
    ensure!(
        [ERROR_SUCCESS, ERROR_FILE_NOT_FOUND].contains(&result),
        "the registry says: {}",
        result.to_hresult().message()
    );
    Ok(())
}
