//! LocalWhisper: transcribe.cpp and llama.cpp each bundle ggml, and one program can only hold one
//! copy. llama-cpp-sys-2 builds it; this crate uses that copy instead of its own.

use std::path::{Path, PathBuf};

fn main() {
    let shared = std::env::var("DEP_LLAMA_ROOT").expect("llama-cpp-sys-2 was built first");
    let root = Path::new("transcribe.cpp");
    println!("cargo:rerun-if-changed=transcribe.cpp");
    println!("cargo:rerun-if-changed=build.rs");

    let mut sources = Vec::new();
    find(&root.join("src"), &mut sources);
    sources.sort();
    let (c, cpp): (Vec<_>, Vec<_>) = sources
        .into_iter()
        .partition(|file| file.extension().is_some_and(|e| e == "c"));

    let mut build = cc::Build::new();
    build
        .include(root.join("include"))
        .include(root.join("src"))
        .include(Path::new(&shared).join("include"))
        // For M_PI on Windows.
        .define("_USE_MATH_DEFINES", None)
        .define("TRANSCRIBE_STATIC", None)
        .define("TRANSCRIBE_BUILD", None)
        .define("TRANSCRIBE_COMMIT", "\"0.6.0\"")
        .flag_if_supported("-fvisibility=hidden")
        .warnings(false)
        // The hot loops are in ggml, so the rest can be small.
        .opt_level_str("s");
    let mut miniz = build.clone();
    miniz.files(c).compile("transcribe_miniz");
    build
        .cpp(true)
        .std("c++17")
        .files(cpp)
        .compile("transcribe");
}

fn find(folder: &Path, sources: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(folder).expect("the sources are here") {
        let path = entry.expect("readable").path();
        if path.is_dir() {
            find(&path, sources);
        } else if path.extension().is_some_and(|e| e == "c" || e == "cpp") {
            sources.push(path);
        }
    }
}
