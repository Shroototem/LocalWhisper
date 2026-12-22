# Vendored libraries

Copies of the libraries, cut down to what LocalWhisper uses.

- `llama-cpp-sys-2` has only the x86 and Vulkan code for Linux and Windows. It stores its GPU programs
  compressed, because they would otherwise take up 37 MB of the program. They are also kept ready-made in
  `shaders/`, because compiling them takes most of the build. If you change their source, they are compiled
  again, which needs `glslc`. `LOCALWHISPER_SAVE_SHADERS=1 ./build.sh` then stores the new ones.
- `whisper-rs-sys` and `transcribe-cpp-sys` use the ggml library from llama.cpp instead of their own, because
  one program can only hold one copy. Only the code for speech to text is left.
- `gpu-headers` has only the declarations that the GPU code needs. After an update of llama.cpp, run
  `vendor/gpu-headers/trim.py` on the full Vulkan and SPIR-V headers again.
