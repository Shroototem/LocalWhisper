# LocalWhisper

Free, private voice typing for any window on Linux and Windows, written in Rust. Hold a key, speak, let go, and
clean text appears where your cursor is. Speech recognition and AI editing both run on your own GPU.
Nothing you say leaves this machine.

## Use it

```
./localwhisper
```

| Do this | Result |
|---|---|
| Hold **Meta+Space**, speak, release | The text is typed into the focused window |
| Tap **Meta+Space** | Hands-free recording (blue bars); tap again to finish |
| **Esc** while recording | Throws the recording away |
| Say "meet at 2, actually scratch that, at 3" | Inserts only the corrected text |

Only the text model changes your words. With AI editing off, you get exactly what the voice model
heard.

Click the tray icon, with either button, for its menu: settings, start or finish a dictation, copy
the last transcript, quit. The icon is blue when ready and red while it listens.

**Settings...** opens one window with every setting: dictation key, microphone, voice and text model,
language, AI editing, sounds, start at login and so on. Changes apply at once.

### Changing the dictation key

In the settings, click the dictation key and press the new one: any key, a combination like
**Meta+E**, or a mouse button. Esc cancels, and left and right click are ignored.

- If another program already uses the key, you are asked first. LocalWhisper only borrows it: the
  other program gets it back when you pick another key or quit. On X11 it does so without asking.
- A mouse button does nothing else while it is the dictation key. Button 5, for example, no longer
  goes forward in the browser until you pick another key or quit.
- The same goes for a plain key like **F**: you could no longer type it.

## Everything is in this folder

| Path | What it is |
|---|---|
| `localwhisper` | The whole app, in one program |
| `models/` | Speech and editing models |
| `config.toml` | The same settings as text. Run `./localwhisper reload` after editing it by hand |
| `history.jsonl` | Your transcripts. Turn this off under `[history]` |

Move or copy the folder anywhere. Only these live outside it: the optional autostart entry (turn it
on again after moving), the shortcut in KDE's settings, and a socket in `$XDG_RUNTIME_DIR` while the
app runs. `borrowed.json` appears while a key or mouse button is borrowed, so that it can be given
back even after a crash.

## Models

The voice model turns speech into text. The text model then tidies that text and applies spoken
corrections. Pick either one in the settings, under Models.

| Voice model | Download | Notes |
|---|---|---|
| Cohere Transcribe 2.0 Nano<br>`cohere-transcribe-2.0-nano-Q4_K_M` | 335 MB | Default. Knows 14 languages: English, French, German, Italian, Spanish, Portuguese, Greek, Dutch, Polish, Chinese, Japanese, Korean, Vietnamese and Arabic |

| Text model | Download | Notes |
|---|---|---|
| Muesli cleanup, LFM2.5 1.2B<br>`lfm25-muesli-v12-Q4_K_M` | 731 MB | Default. Tidies text and applies spoken corrections. English only. Companies with a yearly revenue of 10 million dollars or more may not use it commercially, see its [license](https://huggingface.co/Muesli-HQ/lfm25-1.2b-muesli-cleanup-v12-gguf) |

For other languages, add a Whisper model of your own, see below.

The lists show a readable name, then the exact one with its quantization. A model that is missing is
downloaded when you pick it, and the settings show how far it is and how fast. The trash icon next to
a model deletes it, once you picked another one. All model files are checksum-verified.

The first time a model is used after an update of the app or the graphics driver, loading it takes
longer: about 20 seconds for each of the two.

### Your own model

Press **Add your own...** in the settings to choose a file or paste a name from Hugging Face, run
`./localwhisper models add FILE`, or copy the file into `models/` yourself.

| Format | Voice models | Text models |
|---|---|---|
| GGUF (`.gguf`) | Those made for [transcribe.cpp](https://github.com/handy-computer/transcribe.cpp): Whisper, Cohere Transcribe, Parakeet, Canary, Qwen3-ASR, Voxtral, Moonshine, Granite Speech and more | Any chat model for llama.cpp |
| safetensors | Whisper, Cohere Transcribe 2 | Qwen2, Qwen3, Qwen3.5 |
| whisper.cpp (`.bin`) | Whisper | |

LocalWhisper finds out by itself what a file is for.

To get one from [Hugging Face](https://huggingface.co/models), paste its name, such as
`nvidia/parakeet-tdt-0.6b-v3`, under **Add your own...** and pick one of its files. It is
downloaded, named after the model and its quantization, and used at once.
`./localwhisper models add NAME` does the same with the file marked `*`.

- If the page has no files that work here, you get a GGUF version of exactly that model made by
  someone else. The list says where it is from.
- A text model in several parts (`-00001-of-00003`) is one entry in the list, and all parts are
  downloaded. Voice models in several GGUF files do not work.
- Models that ask you to accept terms first have to be downloaded on their page.
- A safetensors model is converted once, to a GGUF file with 8 bits per number, which is about half
  the size or less. Keep the `.json` files from its download page next to it, and add it with the
  button or the command, because copying it into `models/` is not enough. For other kinds of
  safetensors models, look for a GGUF version.
- Voice models other than Whisper may know fewer languages. If yours does not know the language you
  picked, it tries to detect it.
- For text, small models that were trained to clean up dictation do better than general ones, which
  miss some spoken corrections. Two that work without further setup are
  `hpal007/utter-dictation-cleanup-GGUF` and `Muesli-HQ/qwen35-0.8b-muesli-cleanup-v12-gguf`. If yours was
  trained with its own instructions, put them in a text file with the same name next to it, such as
  `models/my-model.txt` for `models/my-model.gguf`.
- "System prompt" in the settings is what the text model is told to do. You can edit it there, and
  "Reset" brings back the original.
- "Examples" below it shows the text model what to do. Change them or add your own: a line that starts
  with `Said:` and one that starts with `Written:`. They are used with your own system prompt too, so
  change them if they do not fit it. An empty box means no examples.

If an edit comes back broken, far too short, or as an answer instead of your words, the app drops it
and inserts what the voice model heard.

## Commands

`./localwhisper --help` lists them all. The useful ones:

```
./localwhisper toggle                  # bind this to a key on Wayland desktops other than KDE
./localwhisper settings                # open the settings window
./localwhisper status
./localwhisper last                    # print the last transcript
./localwhisper simulate "some text"    # insert text as if you had said it
./localwhisper transcribe file.wav     # 16 kHz WAV
```

## Build

Needs Rust, CMake, Clang and a C++ compiler. The Vulkan and SPIR-V headers are included.

```
./build.sh
```

The result also runs on older systems, down to glibc 2.35 (Ubuntu 22.04). `src/old_systems.cpp` has
the stand-ins for that, and `build.sh` stops if something newer slips in.

From nothing that takes a bit over a minute on 24 threads, and about 15 seconds after a change. While
working on the code, `cargo build` and `cargo test` take a second or two. `cargo test -- --ignored`
also runs the real models on a short clip.

`target/` only speeds up the next build and can be deleted.

## Windows

For 64-bit Windows 10 and 11. On a Linux PC, this builds `localwhisper.exe` and puts it in this folder:

```
./build-windows.sh
```

It needs CMake and Clang, and downloads the other tools once, about 240 MB, into
`~/.cache/localwhisper/windows-tools`, which you can delete any time.

Copy `localwhisper.exe` into a folder of its own on the Windows PC and start it. Copy `models/` along
with it, or it downloads the two models on its first start, 1.5 GB. Everything else on this page is
the same there, apart from this:

- The dictation key is **Win+Space**, which then no longer switches the keyboard layout. A key that
  another program uses is taken without asking.
- Text is pasted with Ctrl+V.
- Windows warns about a program from an unknown publisher, because it is not signed. Choose "More info",
  then "Run anyway".
- The icon may first be behind the arrow next to the clock.
- Text does not reach the window of a program that runs as administrator. It is copied instead.
- Commands go like `localwhisper.exe status`. The terminal does not wait for them, so the answer comes
  after the next prompt. In PowerShell, add `| Out-Host`, and in cmd, start them with `start /wait`.
- To see what the app has to say, start it with `localwhisper.exe 2> log.txt`.
- Only the autostart entry, in the registry, is kept outside the folder.

This has not been tried on a real Windows PC yet, only with Wine. If it crashes on the graphics card,
put `use_gpu = false` in `config.toml`.

## Requirements and limits

- Any X11 desktop, or a Wayland desktop with clipboard control and layer-shell: KDE Plasma, Hyprland,
  Sway and similar. On Wayland it has only been tested on KDE Plasma 6.8, and the hold-to-talk key is
  KDE-only.
- A PC processor with AVX2 (any since about 2015) and any GPU with Vulkan drivers. Turn off
  "Use the graphics card" for CPU only, which is much slower.
- On Wayland, write access to `/dev/uinput`, to press the paste keys. Steam and KDE Connect both set this up.
  Without it the text is copied and you press Ctrl+V. To allow it yourself, put this in
  `/etc/udev/rules.d/60-uinput.rules` and reboot:
  `KERNEL=="uinput", SUBSYSTEM=="misc", TAG+="uaccess", OPTIONS+="static_node=uinput"`

## How it works

`src/` is the app: `audio` records, `stt` finds speech (Silero) and transcribes it (whisper.cpp for
`.bin` files, transcribe.cpp for GGUF), `numbers`, `text` and `editor` clean it up (with a language model
through llama.cpp), `insert` pastes it and restores your clipboard, `daemon` ties it together, and
`supervisor` restarts it after a crash.
For that last part the app runs as two processes of the same program: a tiny watcher and the app.
`hotkey` gets the dictation key from KDE, and `x11/` has everything for X11 desktops. `settings` is the settings window (`look` is its style,
`capture` records a new key, `pick` asks for a file), a third process that only exists while the window is open.
`windows/` has the Windows version of each file that has the same name there.
`models` downloads and lists the models, `hub` looks them up on Hugging Face, `gguf` looks into GGUF files, and `convert` makes them from
safetensors.

The libraries in `vendor/` are copies, cut down to what this program uses:

- `llama-cpp-sys-2` has only the x86 and Vulkan code for Linux and Windows, and stores its GPU programs compressed. They
  would otherwise take up 37 MB of the program. They are also kept ready-made in `shaders/`, because
  compiling them takes most of the build. If you change their source, they are compiled again, which
  needs `glslc`; `LOCALWHISPER_SAVE_SHADERS=1 ./build.sh` then stores the new ones.
- `whisper-rs-sys` and `transcribe-cpp-sys` use the ggml library from llama.cpp instead of their own,
  because one program can only hold one copy. Only the code for speech to text is left.
- `gpu-headers` has only the declarations that the GPU code needs. After an update of llama.cpp, run
  `vendor/gpu-headers/trim.py` on the full Vulkan and SPIR-V headers again.

## License

[MIT](LICENSE). The code in `vendor/` keeps its own licenses, and the models you download have theirs.
