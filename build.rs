//! Links the stand-ins that let the program start on older systems.

fn main() {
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
