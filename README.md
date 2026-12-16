# WhisperSTT

Free, private voice typing for any window on Linux, written in Rust. Hold a key, speak, let go, and
clean text appears where your cursor is. Speech recognition and AI editing both run on your own GPU.
Nothing you say leaves this machine.

## Use it

```
./whisperstt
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

Left-click the tray icon to start or finish a dictation. Right-click it and choose **Settings...**
for one window with every setting: dictation key, microphone, speech model, language, AI editing,
sounds, start at login and so on. Changes apply at once.

### Changing the dictation key

In the settings, click the dictation key and press the new one: any key, a combination like
**Meta+E**, or a mouse button. Esc cancels, and left and right click are ignored.

- If another program already uses the key, you are asked first. WhisperSTT only borrows it: the
  other program gets it back when you pick another key or quit.
- A mouse button does nothing else while it is the dictation key. Button 5, for example, no longer
  goes forward in the browser until you pick another key or quit.
- The same goes for a plain key like **F**: you could no longer type it.

## Everything is in this folder

| Path | What it is |
|---|---|
| `whisperstt` | The whole app, in one program |
| `models/` | Speech and editing models |
| `config.toml` | The same settings as text. Run `./whisperstt reload` after editing it by hand |
| `history.jsonl` | Your transcripts. Turn this off under `[history]` |

Move or copy the folder anywhere. Only these live outside it: the optional autostart entry (turn it
on again after moving), the shortcut in KDE's settings, and a socket in `$XDG_RUNTIME_DIR` while the
app runs. `borrowed.json` appears while a key or mouse button is borrowed, so that it can be given
back even after a crash.

## Models

| Model | Download | Notes |
|---|---|---|
| Large v3 Turbo, compressed | 574 MB | Default |
| Large v3 Turbo, full | 1.6 GB | Most accurate |
| AI editor (Utter cleanup, Qwen3 1.7B) | 1.4 GB | Spoken corrections, fillers, lists. English |

A model that is missing is downloaded when it is needed, for example when you pick it in
the settings.
The app never looks for updates on its own, only when you press "Check now" in the settings or run
`./whisperstt models check`. All downloads are checksum-verified.

Names it keeps getting wrong go under "Names and words to spell correctly" in the settings, and fixed
substitutions under "Always replace".

## Commands

`./whisperstt --help` lists them all. The useful ones:

```
./whisperstt toggle                  # bind this to a key on desktops other than KDE
./whisperstt settings                # open the settings window
./whisperstt status
./whisperstt last                    # print the last transcript
./whisperstt simulate "some text"    # insert text as if you had said it
./whisperstt transcribe file.wav     # 16 kHz WAV
```

## Build

Needs Rust, CMake, Clang, a C++ compiler and `glslc` (Arch: `shaderc`). The Vulkan and
SPIR-V headers are included.

```
./build.sh
```

This takes a few minutes, because the program is optimised for size in one piece on one core. While
working on the code, `cargo build --profile quick` uses all cores and rebuilds in seconds, and
`cargo test --profile quick` runs the tests.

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
`capture` records a new key), a third process that only exists while the window is open.

Two libraries in `vendor/` are copies with small changes, each marked "WhisperSTT":

- `llama-cpp-sys-2` has only the CPU and Vulkan code, and stores its GPU programs compressed. They
  would otherwise take up 37 MB of the program.
- `whisper-rs-sys` uses the ggml library from llama.cpp instead of its own, because one program can
  only hold one copy.
