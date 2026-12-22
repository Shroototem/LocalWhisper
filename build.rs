//! Linux: links the stand-ins that let the program start on older systems.
//! Windows: puts the icon, the name, and what the program asks of Windows into it.

use std::path::Path;

#[allow(dead_code)]
#[path = "src/icon.rs"]
mod icon;

fn main() {
    let out = std::env::var("OUT_DIR").expect("cargo sets it");
    match std::env::var("CARGO_CFG_TARGET_OS").as_deref() {
        Ok("windows") => resources(Path::new(&out)),
        _ => {
            old_systems();
            // Keeps functions with the same code only once: 0.3 MB less. ggml compares the addresses
            // of a few functions. Those are in a section of their own, which this leaves alone.
            println!("cargo:rustc-link-arg-bins=-Wl,--icf=all");
        }
    }
}

fn old_systems() {
    println!("cargo:rerun-if-changed=src/old_systems.cpp");
    let mut build = cc::Build::new();
    build
        .cpp(true)
        .std("c++17")
        .flag("-fno-builtin")
        // Only for this program, not for the libraries it loads.
        .flag("-fvisibility=hidden");
    // As an object, not a library: a library would only be looked at for what is still missing.
    for object in build.file("src/old_systems.cpp").compile_intermediates() {
        println!("cargo:rustc-link-arg={}", object.display());
    }
}

fn resources(out: &Path) {
    println!("cargo:rerun-if-changed=src/icon.rs");
    println!("cargo:rerun-if-changed=src/windows/localwhisper.manifest");
    let version = std::env::var("CARGO_PKG_VERSION").expect("cargo sets it");
    let manifest = std::path::absolute("src/windows/localwhisper.manifest").expect("has a path");
    let numbers = version.replace('.', ",");
    let script = format!(
        r#"1 ICON "icon.ico"
1 24 "{manifest}"
1 VERSIONINFO
FILEVERSION {numbers},0
PRODUCTVERSION {numbers},0
FILETYPE 1
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904b0"
    BEGIN
      VALUE "FileDescription", "LocalWhisper"
      VALUE "ProductName", "LocalWhisper"
      VALUE "InternalName", "localwhisper"
      VALUE "OriginalFilename", "localwhisper.exe"
      VALUE "FileVersion", "{version}"
      VALUE "ProductVersion", "{version}"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x409, 1200
  END
END
"#,
        manifest = manifest.display().to_string().replace('\\', "/"),
    );
    std::fs::write(out.join("icon.ico"), ico()).expect("writing the icon");
    std::fs::write(out.join("localwhisper.rc"), script).expect("writing the resources");
    let done = std::process::Command::new("x86_64-w64-mingw32-windres")
        .args(["localwhisper.rc", "localwhisper.res.o"])
        .current_dir(out)
        .status()
        .expect("x86_64-w64-mingw32-windres is missing; build with ./build-windows.sh");
    assert!(done.success(), "the resources did not compile");
    let object = out.join("localwhisper.res.o");
    println!("cargo:rustc-link-arg-bins={}", object.display());
}

/// The icon in all sizes Windows shows, as an .ico file.
fn ico() -> Vec<u8> {
    let sizes = [16u32, 20, 24, 32, 40, 48, 64, 128];
    let mut index = [0u16, 1, sizes.len() as u16].map(u16::to_le_bytes).concat();
    let mut images = Vec::new();
    for size in sizes {
        // One bit for each pixel, in whole groups of 32. All clear: the colours say it already.
        let mask = vec![0; (size.div_ceil(32) * 4 * size) as usize];
        let start = images.len();
        // The height counts the mask too.
        for number in [40, size, 2 * size, 1 | 32 << 16, 0, 0, 0, 0, 0, 0] {
            images.extend(number.to_le_bytes());
        }
        let picture: Vec<[u8; 4]> = icon::draw(size, icon::Look::Ready).straight().collect();
        // From the bottom up.
        for row in picture.chunks(size as usize).rev() {
            images.extend(row.iter().flat_map(|[r, g, b, a]| [*b, *g, *r, *a]));
        }
        images.extend(mask);
        index.extend([size as u8, size as u8, 0, 0, 1, 0, 32, 0]);
        index.extend(((images.len() - start) as u32).to_le_bytes());
        index.extend((6 + 16 * sizes.len() as u32 + start as u32).to_le_bytes());
    }
    [index, images].concat()
}
