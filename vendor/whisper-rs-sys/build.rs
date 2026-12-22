//! LocalWhisper: whisper.cpp and llama.cpp each bundle ggml, and one program can only hold one copy.
//! llama-cpp-sys-2 builds it; this crate uses that copy instead of its own.

use std::path::PathBuf;

const VERSION: &str = "1.8.3";

fn main() {
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let shared = std::env::var("DEP_LLAMA_ROOT").expect("llama-cpp-sys-2 was built first");
    let headers = PathBuf::from(shared).join("include");
    for changed in ["build.rs", "wrapper.h", "whisper.cpp"] {
        println!("cargo:rerun-if-changed={changed}");
    }

    bindgen::Builder::default()
        .header("wrapper.h")
        .clang_arg("-Iwhisper.cpp")
        .clang_arg(format!("-I{}", headers.display()))
        .generate()
        .expect("whisper.h is readable")
        .write_to_file(out.join("bindings.rs"))
        .unwrap();

    cc::Build::new()
        .cpp(true)
        .std("c++17")
        .file("whisper.cpp/whisper.cpp")
        .include("whisper.cpp")
        .include(headers)
        .define("WHISPER_VERSION", format!("\"{VERSION}\"").as_str())
        .define("NDEBUG", None)
        // The heavy work is in ggml.
        .opt_level_str("s")
        .warnings(false)
        .compile("whisper");
    println!("cargo:WHISPER_CPP_VERSION={VERSION}");
}
