# LocalWhisper

**Free, private voice typing for any window on Linux and Windows.** Hold a key, speak, let go, and clean
text appears where your cursor is.

- **Private.** Speech recognition and AI editing run on your own computer. Nothing you say leaves it.
- **Understands corrections.** "Meet at 2, actually scratch that, at 3" becomes "Meet at 3."
- **Portable.** One program in one folder, with its models and settings.
- **Your choice of models.** Use the built-in picks or add your own from Hugging Face.

## Quick start

You need Rust, CMake, Clang, a C++ compiler and a GPU with Vulkan drivers.

```
git clone https://github.com/Shroototem/LocalWhisper.git
cd LocalWhisper
./build.sh
./localwhisper
```

The first start downloads the two models, about 1.1 GB. For Windows, see [below](#windows).

| Do this | Result |
|---|---|
| Hold **Meta+Space**, speak, release | Your words are typed into the focused window |
| Tap **Meta+Space** | Hands-free recording; tap again to finish |
| Press **Esc** while recording | Throws the recording away |

Click the tray icon for the settings, your last transcript, and to quit. It is blue when ready and red
while it listens.

## Settings

Everything is in one window, and changes apply at once.

- **Dictation key:** click it and press any key, combination or mouse button. While it is the dictation
  key, it does nothing else. If another program uses it, LocalWhisper borrows it and gives it back later.
- **AI editing:** removes filler words and applies spoken corrections. English only. If an edit looks
  broken, you get what the voice model heard instead. That check is looser with your own system prompt.
- **Finished text:** paste it, type it key by key for windows that do not take a paste, or only copy it. You
  can set the delay between keys. On Linux, text with a letter that your keyboard lacks is pasted instead.
- **System prompt and examples:** tell and show the text model how to edit. Each example is a `Said:` line
  and a `Written:` line. "Reset" brings back the originals.

<details>
<summary>Files in the folder</summary>

| Path | What it is |
|---|---|
| `localwhisper` | The whole app |
| `models/` | Voice and text models |
| `config.toml` | The settings as text. Run `./localwhisper reload` after editing it by hand |
| `history.jsonl` | Your transcripts, unless you turn "Keep a history" off |
| `borrowed.json` | Only there while a key is borrowed, to give it back even after a crash |

You can move the folder anywhere. Turn "Start at login" off and on again afterwards. Outside the folder
there are only that autostart entry, the shortcut in KDE's settings, and a socket while the app runs.

</details>

## Models

| Default model | Job | Size | Languages |
|---|---|---|---|
| Cohere Transcribe 2.0 Nano | Turns speech into text | 335 MB | English, French, German, Italian, Spanish, Portuguese, Greek, Dutch, Polish, Chinese, Japanese, Korean, Vietnamese, Arabic |
| Muesli cleanup, LFM2.5 1.2B | Tidies the text | 731 MB | English |

Companies with a yearly revenue of 10 million dollars or more may not use the Muesli model commercially, see its
[license](https://huggingface.co/Muesli-HQ/lfm25-1.2b-muesli-cleanup-v12-gguf).

**To add your own,** press "Add your own..." in the settings, then choose a file or paste a name from
[Hugging Face](https://huggingface.co/models), such as `nvidia/parakeet-tdt-0.6b-v3`. For other languages,
add a Whisper model.

| Format | Voice models | Text models |
|---|---|---|
| GGUF | Made for [transcribe.cpp](https://github.com/handy-computer/transcribe.cpp): Whisper, Parakeet, Canary, Voxtral, Moonshine and more | Any chat model for llama.cpp |
| safetensors | Whisper, Cohere Transcribe 2 | Qwen2, Qwen3, Qwen3.5 |
| whisper.cpp (`.bin`) | Whisper | |

<details>
<summary>Tips for your own models</summary>

- **Text models:** small ones trained to clean up dictation work best. `hpal007/utter-dictation-cleanup-GGUF`
  and `Muesli-HQ/qwen35-0.8b-muesli-cleanup-v12-gguf` need no further setup.
- **Own instructions:** if a text model was trained with its own, put them next to it in a text file with the
  same name, such as `models/my-model.txt` for `models/my-model.gguf`.
- **No usable files on a page:** you are offered a GGUF version of the same model made by someone else. The
  list says where it is from.
- **Terms to accept:** download such models on their page, then add the file.
- **safetensors:** keep the `.json` files from the download page next to the file, and add it in the settings.
  Copying it into `models/` is not enough. It is converted once, to about half the size or less.
- **Several parts:** this works for text models, but not for voice models in GGUF format.
- **Slow first load:** after an update of the app or the graphics driver, each model takes about 20 seconds
  longer once.

</details>

## Commands

```
./localwhisper toggle                  # start or finish a dictation
./localwhisper last                    # print the last transcript
./localwhisper transcribe file.wav     # transcribe a 16 kHz WAV file
./localwhisper simulate "some text"    # insert text as if you had said it
./localwhisper --help                  # all commands
```

## Requirements

- **Processor:** any PC processor with AVX2, so most since about 2015.
- **Graphics:** any GPU with Vulkan drivers. It also works without one, but much slower: turn off "Use the
  graphics card".
- **Linux:** glibc 2.35 or newer (Ubuntu 22.04), with X11 or with a Wayland desktop such as KDE Plasma,
  Hyprland or Sway. On Wayland, only KDE Plasma 6.8 has been tested.
- **Windows:** 64-bit Windows 10 or 11.

**Wayland without KDE:** holding a key does not work there. Bind `./localwhisper toggle` to a key in your
desktop's settings instead.

**Text is only copied, not pasted?** On Wayland, LocalWhisper needs write access to `/dev/uinput`. Steam and KDE
Connect set this up. To do it yourself, put this line in `/etc/udev/rules.d/60-uinput.rules` and reboot:

```
KERNEL=="uinput", SUBSYSTEM=="misc", TAG+="uaccess", OPTIONS+="static_node=uinput"
```

## Windows

Build `localwhisper.exe` on a Linux PC with CMake and Clang. The other tools are downloaded once, about
240 MB, into `~/.cache/localwhisper/windows-tools`.

```
./build-windows.sh
```

Copy the program into a folder of its own on the Windows PC and start it. Windows warns about an unknown
publisher, because it is not signed: choose "More info", then "Run anyway".

It has only been tried with Wine so far, not on a real Windows PC. If it crashes on the graphics card, put
`use_gpu = false` in `config.toml`.

<details>
<summary>What is different on Windows</summary>

- The dictation key is **Win+Space**, which then no longer switches the keyboard layout. A key that another
  program uses is taken without asking.
- The tray icon may be hidden behind the arrow next to the clock.
- Text does not reach programs that run as administrator. It is copied instead.
- The terminal does not wait for commands such as `localwhisper.exe status`. Add `| Out-Host` in PowerShell, or
  start them with `start /wait` in cmd.
- For a log, start it with `localwhisper.exe 2> log.txt`.

</details>

## Development

`cargo build` and `cargo test` are quick while you work. `cargo test -- --ignored` also runs the real models.
`./build.sh` makes the final program and checks that it still runs on older systems.

<details>
<summary>Where things are in <code>src/</code></summary>

| Files | Job |
|---|---|
| `daemon`, `supervisor`, `worker` | Tie it together; restart the app after a crash; run the models |
| `hotkey`, `keys`, `capture` | The dictation key |
| `audio`, `hush`, `stt` | Record, mute other recordings, turn speech into text |
| `numbers`, `text`, `editor` | Write numbers, check the text, edit it with the text model |
| `insert` | Paste the text and restore the clipboard |
| `settings`, `look`, `pick` | The settings window, its style, the file picker |
| `models`, `hub`, `gguf`, `convert` | Download, look up, inspect and convert models |
| `x11/`, `windows/` | What is different on X11 and Windows |

The libraries in `vendor/` are cut-down copies, see [vendor/README.md](vendor/README.md).

</details>

## License

[MIT](LICENSE). The code in `vendor/` and the models have their own licenses.
