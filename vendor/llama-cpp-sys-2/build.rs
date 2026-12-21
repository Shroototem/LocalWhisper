//! LocalWhisper: builds llama.cpp, and the one ggml that whisper.cpp and transcribe.cpp also use, for
//! the processor and for Vulkan.

use std::env;
use std::path::{Path, PathBuf};

fn main() {
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let source = env::current_dir().unwrap().join("llama.cpp");
    for changed in ["build.rs", "wrapper.h", "llama.cpp", "shaders"] {
        println!("cargo:rerun-if-changed={changed}");
    }

    bindgen::Builder::default()
        .header("wrapper.h")
        .clang_arg(format!("-I{}", source.join("include").display()))
        .clang_arg(format!("-I{}", source.join("ggml/include").display()))
        .derive_partialeq(true)
        .allowlist_item("(ggml|gguf|llama)_.*")
        .allowlist_recursively(false)
        .raw_line("type FILE = ::std::os::raw::c_void;")
        .prepend_enum_name(false)
        .generate()
        .expect("the headers are readable")
        .write_to_file(out.join("bindings.rs"))
        .unwrap();

    let mut config = cmake::Config::new(&source);
    config.profile("Release").always_configure(false);
    for off in [
        "LLAMA_BUILD_TESTS",
        "LLAMA_BUILD_EXAMPLES",
        "LLAMA_BUILD_SERVER",
        "LLAMA_BUILD_TOOLS",
        "LLAMA_BUILD_APP",
        "LLAMA_BUILD_COMMON",
        "LLAMA_CURL",
        "LLAMA_SUBPROCESS",
        "MTMD_VIDEO",
        "BUILD_SHARED_LIBS",
        "GGML_NATIVE",
        "GGML_OPENMP",
    ] {
        config.define(off, "OFF");
    }
    config.define("GGML_VULKAN", "ON");
    config.define("LLAMA_BUILD_MTMD", "ON");
    // Compile the libraries side by side instead of one after the other.
    config.define("CMAKE_OPTIMIZE_DEPENDENCIES", "ON");
    if env::var_os("CMAKE_BUILD_PARALLEL_LEVEL").is_none() {
        let threads = std::thread::available_parallelism().unwrap();
        config.env("CMAKE_BUILD_PARALLEL_LEVEL", threads.to_string());
    }

    // The same processor features as the Rust code, see .cargo/config.toml.
    let flags = env::var("CARGO_ENCODED_RUSTFLAGS").unwrap_or_default();
    if let Some((_, cpu)) = flags.split('\x1f').find_map(|f| f.split_once("target-cpu=")) {
        let march = format!("-march={cpu}");
        config.cflag(&march).cxxflag(&march);
    }
    let features = env::var("CARGO_CFG_TARGET_FEATURE").unwrap_or_default();
    for (feature, option) in [
        ("sse4.2", "GGML_SSE42"),
        ("avx", "GGML_AVX"),
        ("avx2", "GGML_AVX2"),
        ("bmi2", "GGML_BMI2"),
        ("f16c", "GGML_F16C"),
        ("fma", "GGML_FMA"),
        ("avxvnni", "GGML_AVX_VNNI"),
        ("avx512bf16", "GGML_AVX512_BF16"),
        ("avx512vbmi", "GGML_AVX512_VBMI"),
        ("avx512vnni", "GGML_AVX512_VNNI"),
    ] {
        if features.split(',').any(|f| f == feature) {
            config.define(option, "ON");
        }
    }

    let shaders = Shaders::new();
    if shaders.usable() {
        config.define("LOCALWHISPER_SHADERS", &shaders.saved);
    }
    config.build();
    shaders.finish(&out);

    for folder in ["lib", "lib64"] {
        println!("cargo:rustc-link-search={}", out.join(folder).display());
    }
    // mtmd needs it, but llama.cpp does not install it.
    let hash = out.join("build/vendor/hash");
    println!("cargo:rustc-link-search={}", hash.display());
    for library in ["ggml-base", "ggml-cpu", "ggml-vulkan", "ggml", "llama", "mtmd", "vendor-hash"] {
        println!("cargo:rustc-link-lib=static={library}");
    }
    if env::var("CARGO_CFG_TARGET_OS").unwrap() == "windows" {
        // Part of the program, so that no .dll has to come with it. Vulkan is loaded when the
        // program runs, see ggml-vulkan-windows.cpp.
        println!("cargo:rustc-link-lib=static:-bundle=c++");
    } else {
        println!("cargo:rustc-link-lib=vulkan");
        println!("cargo:rustc-link-lib=stdc++");
    }
}

/// Compiling the GPU programs takes minutes of processor time and gives the same result
/// on every machine, so it is kept in `shaders/`. If their source has changed since, they are
/// compiled again; with LOCALWHISPER_SAVE_SHADERS set, the result also replaces what is in `shaders/`.
struct Shaders {
    saved: PathBuf,
    source_sum: String,
}

impl Shaders {
    fn new() -> Self {
        println!("cargo:rerun-if-env-changed=LOCALWHISPER_SAVE_SHADERS");
        let root = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
        let source = root.join("llama.cpp/ggml/src/ggml-vulkan/vulkan-shaders");
        let mut files: Vec<PathBuf> = std::fs::read_dir(source)
            .expect("the shader sources are there")
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.is_file())
            .collect();
        files.sort();
        // FNV-1a: this only has to notice changes.
        let mut sum = 0xcbf29ce484222325u64;
        for file in files {
            for byte in std::fs::read(file).unwrap() {
                sum = (sum ^ u64::from(byte)).wrapping_mul(0x100000001b3);
            }
        }
        Self {
            saved: root.join("shaders"),
            source_sum: format!("{sum:016x}"),
        }
    }

    fn usable(&self) -> bool {
        env::var_os("LOCALWHISPER_SAVE_SHADERS").is_none()
            && std::fs::read_to_string(self.saved.join("source.sum"))
                .is_ok_and(|sum| sum.trim() == self.source_sum)
    }

    /// Put the GPU programs where src/shaders.rs looks for them.
    fn finish(&self, out_dir: &Path) {
        let target = out_dir.join("shaders.zst");
        if self.usable() {
            std::fs::copy(self.saved.join("shaders.zst"), target).unwrap();
            return;
        }
        let built = out_dir.join("build/ggml/src/ggml-vulkan");
        std::fs::write(&target, pack(&built.join("vulkan-shaders.spv"))).unwrap();
        if env::var_os("LOCALWHISPER_SAVE_SHADERS").is_none() {
            return;
        }
        std::fs::create_dir_all(&self.saved).unwrap();
        for name in ["shaders.cmake", "ggml-vulkan-shaders.hpp"] {
            std::fs::copy(built.join(name), self.saved.join(name)).unwrap();
        }
        std::fs::copy(target, self.saved.join("shaders.zst")).unwrap();
        let mut code = String::from("#include \"ggml-vulkan-shaders.hpp\"\n");
        for file in sorted(&built, "cpp") {
            let text = std::fs::read_to_string(file).unwrap();
            let lines = text.lines().filter(|l| !l.starts_with("#include"));
            code.extend(lines.flat_map(|l| [l, "\n"]));
        }
        std::fs::write(self.saved.join("shaders.cpp"), code).unwrap();
        std::fs::write(self.saved.join("source.sum"), &self.source_sum).unwrap();
    }
}

fn sorted(dir: &Path, extension: &str) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .expect("the shaders were built")
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|e| e == extension))
        .collect();
    files.sort();
    files
}

/// All GPU programs in one compressed file. Variants of one are nearly the same, and next to each
/// other when sorted.
fn pack(dir: &Path) -> Vec<u8> {
    let (mut index, mut data) = (String::new(), Vec::new());
    for file in sorted(dir, "spv") {
        let bytes = std::fs::read(&file).unwrap();
        let name = file.file_stem().unwrap().to_str().unwrap();
        index += &format!("{name} {}\n", bytes.len());
        data.extend(bytes);
    }
    let mut all = (index + "\n").into_bytes();
    // The programs are made of 4-byte words. The first bytes of all of them, then all second bytes
    // and so on, compress to 12% less: 5.0 MB instead of 5.7 MB. src/shaders.rs undoes it.
    assert!(data.len() % 4 == 0, "a shader is not made of whole words");
    all.extend((0..4).flat_map(|i| data.iter().skip(i).step_by(4)));
    let mut packer = zstd::bulk::Compressor::new(19).unwrap();
    packer.window_log(27).unwrap();
    packer.long_distance_matching(true).unwrap();
    let mut packed = (all.len() as u32).to_le_bytes().to_vec();
    packed.extend(packer.compress(&all).unwrap());
    packed
}

