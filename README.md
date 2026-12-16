# LocalWhisper

Free, private voice typing for any window on Linux, written in Rust. Hold a key, speak, let go, and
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
| Say only "scratch that" within a minute | Deletes the text just inserted |
| Say "new line" or "new paragraph" | Line breaks |

"Scratch that" on its own works by pressing Backspace, so say it before you move the cursor or
switch windows.

Click the tray icon, with either button, for its menu: settings, start or finish a dictation, copy
the last transcript, quit. The icon is blue when ready and red while it listens.

**Settings...** opens one window with every setting: dictation key, microphone, voice and text model,
language, AI editing, sounds, start at login and so on. Changes apply at once.

### Changing the dictation key

In the settings, click the dictation key and press the new one: any key, a combination like
**Meta+E**, or a mouse button. Esc cancels, and left and right click are ignored.

- If another program already uses the key, you are asked first. LocalWhisper only borrows it: the
  other program gets it back when you pick another key or quit.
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
corrections. Pick either one in the settings, under Speech and Text.

| Voice model | Download | Notes |
|---|---|---|
| OpenAI Whisper Large v3 Turbo, Q5_0 compressed | 574 MB | Default |
| OpenAI Whisper Large v3 Turbo | 1.6 GB | A little more accurate |
| OpenAI Whisper Large v3, Q5_0 compressed | 1.1 GB | Slower. Can translate into English |
| OpenAI Whisper Large v3 | 3.1 GB | Slowest. Can translate into English |
| OpenAI Whisper Small, Q5_1 compressed | 190 MB | Less accurate. For slow computers |

| Text model | Download | Notes |
|---|---|---|
| Utter Dictation Cleanup, Qwen3 1.7B, Q6_K | 1.4 GB | Default |
| Utter Dictation Cleanup, Gemma 4 E2B, Q6_K | 3.3 GB | Larger and slower, not clearly better |

A model that is missing is downloaded when you pick it. The app never looks for updates on its own,
only when you press "Check now" in the settings or run `./localwhisper models check`. All downloads are
checksum-verified.

The first time a model is used after an update of the app or the graphics driver, loading it takes
longer: about 15 seconds for the default text model and over a minute for the large one.

### Your own model

Press **Add your own...** in the settings, run `./localwhisper models add FILE`, or copy the file into
`models/` yourself.

- Voice: any Whisper model for whisper.cpp (`.bin`).
- Text: any chat model for llama.cpp (`.gguf`). Small ones that were trained to clean up dictation do
  much better than general ones. If yours was trained with its own instructions, put them in a text
  file with the same name next to it, such as `models/my-model.txt` for `models/my-model.gguf`.

If an edit comes back broken or far too short, the app drops it and uses simple rules instead.

Names it keeps getting wrong go under "Names and words to spell correctly" in the settings, and fixed
substitutions under "Always replace".

## Commands

`./localwhisper --help` lists them all. The useful ones:

```
./localwhisper toggle                  # bind this to a key on desktops other than KDE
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

## Requirements and limits

- A Wayland desktop with clipboard control and layer-shell: KDE Plasma, Hyprland, Sway and similar.
  It has only been tested on KDE Plasma 6.8. The hold-to-talk key is KDE-only.
- A PC processor with AVX2 (any since about 2015) and any GPU with Vulkan drivers. Turn off
  "Use the graphics card" for CPU only, which is much slower.
- Write access to `/dev/uinput`, to press the paste keys. Steam and KDE Connect both set this up.
  Without it the text is copied and you press Ctrl+V. To allow it yourself, put this in
  `/etc/udev/rules.d/60-uinput.rules` and reboot:
  `KERNEL=="uinput", SUBSYSTEM=="misc", TAG+="uaccess", OPTIONS+="static_node=uinput"`

## How it works

`src/` is the app: `audio` records, `stt` finds speech (Silero) and transcribes it (whisper.cpp),
`text` and `editor` clean it up (rules, and a language model through llama.cpp), `insert` pastes it
and restores your clipboard, `daemon` ties it together, and `supervisor` restarts it after a crash.
For that last part the app runs as two processes of the same program: a tiny watcher and the app.
`hotkey` gets the dictation key from KDE. `settings` is the settings window (`look` is its style,
`capture` records a new key, `pick` asks for a file), a third process that only exists while the window is open.

Two libraries in `vendor/` are copies with small changes, each marked "LocalWhisper":

- `llama-cpp-sys-2` has only the CPU and Vulkan code, and stores its GPU programs compressed. They
  would otherwise take up 37 MB of the program. They are also kept ready-made in `shaders/`, because
  compiling them takes most of the build. If you change their source, they are compiled again, which
  needs `glslc`; `LOCALWHISPER_SAVE_SHADERS=1 ./build.sh` then stores the new ones.
- `whisper-rs-sys` uses the ggml library from llama.cpp instead of its own, because one program can
  only hold one copy.

## License

[MIT](LICENSE). The code in `vendor/` keeps its own licenses, and the models you download have theirs.
