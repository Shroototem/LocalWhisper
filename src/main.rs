#![cfg_attr(windows, windows_subsystem = "windows")]

mod audio;
#[cfg_attr(windows, path = "windows/autostart.rs")]
mod autostart;
#[cfg_attr(windows, path = "windows/capture.rs")]
mod capture;
mod config;
mod convert;
mod daemon;
#[cfg_attr(windows, path = "windows/desktop.rs")]
mod desktop;
mod editor;
mod gguf;
mod history;
#[cfg_attr(windows, path = "windows/hotkey.rs")]
mod hotkey;
mod hub;
#[cfg_attr(windows, path = "windows/hush.rs")]
mod hush;
mod icon;
#[cfg_attr(windows, path = "windows/insert.rs")]
mod insert;
mod keys;
mod look;
mod models;
mod overlay;
mod paths;
#[cfg_attr(windows, path = "windows/pick.rs")]
mod pick;
#[cfg(any(windows, test))]
mod resample;
mod settings;
#[cfg_attr(windows, path = "windows/socket.rs")]
mod socket;
mod stt;
mod supervisor;
mod text;
mod tray;
#[cfg(windows)]
mod windows;
mod worker;
#[cfg(target_os = "linux")]
mod x11;

use anyhow::{Result, anyhow};
use std::ffi::OsString;
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

const ABOUT: &str = "Private voice typing for any window. Run without a command to start the app";

/// Name, what it takes, and what it does.
type Entry = (&'static str, &'static str, &'static str);

const COMMANDS: [Entry; 15] = [
    (
        "toggle",
        "",
        "Start dictating, or finish and insert the text",
    ),
    ("start", "", "Start dictating hands-free"),
    ("stop", "", "Finish and insert the text"),
    ("cancel", "", "Throw the current recording away"),
    ("status", "", "Show what the running app is doing"),
    ("settings", "", "Open the settings window"),
    (
        "settings-window",
        "",
        "The window itself, started by the running app",
    ),
    ("reload", "", "Apply config.toml after editing it by hand"),
    ("quit", "", "Stop the running app"),
    ("last", "", "Print the last transcript"),
    ("devices", "", "List microphones"),
    ("models", "", "List, switch, or update models"),
    (
        "transcribe",
        "FILE",
        "Transcribe a 16 kHz WAV file and print the text",
    ),
    (
        "simulate",
        "TEXT",
        "Insert text as if you had said it, to try out spoken corrections",
    ),
    ("autostart", "STATE", "Start the app at login"),
];

const MODEL_COMMANDS: [Entry; 4] = [
    ("use", "FILE", "Use a model, downloading it first if needed"),
    (
        "add",
        "SOURCE",
        "Use a model of your own: a GGUF, safetensors or whisper.cpp (.bin) file, or the name of \
         a model on Hugging Face, such as nvidia/parakeet-tdt-0.6b-v3",
    ),
    ("check", "", "Ask Hugging Face whether newer versions exist"),
    (
        "update",
        "",
        "Check, then download newer versions of the installed models",
    ),
];

/// Not listed.
const HIDDEN: &str = "settings-window";

const HELP: Entry = (
    "help",
    "",
    "Print this message or the help of the given subcommand(s)",
);

/// What `entry` is part of, and the commands it has, if any.
fn commands(entry: Option<Entry>) -> Option<&'static [Entry]> {
    match entry.map(|e| e.0) {
        None => Some(&COMMANDS),
        Some("models") => Some(&MODEL_COMMANDS),
        Some(_) => None,
    }
}

fn usage(path: &[&str], entry: Option<Entry>) -> String {
    let mut usage = ["localwhisper"]
        .iter()
        .chain(path)
        .copied()
        .collect::<Vec<_>>()
        .join(" ");
    match entry {
        _ if commands(entry).is_some() => usage += " [COMMAND]",
        Some((_, "", _)) | None => {}
        Some((_, value, _)) => usage += &format!(" <{value}>"),
    }
    usage
}

fn help(path: &[&str], entry: Option<Entry>) -> String {
    let about = entry.map_or(ABOUT, |e| e.2);
    let mut out = format!("{about}\n\nUsage: {}\n", usage(path, entry));
    if let Some(list) = commands(entry) {
        let shown: Vec<_> = list
            .iter()
            .chain([&HELP])
            .filter(|e| e.0 != HIDDEN)
            .collect();
        let width = shown.iter().map(|e| e.0.len()).max().unwrap_or(0);
        out += "\nCommands:\n";
        for (name, _, about) in shown {
            out += &format!("  {name:width$}  {about}\n");
        }
    } else if let Some((_, value, _)) = entry.filter(|e| !e.1.is_empty()) {
        let values = if value == "STATE" {
            "[possible values: on, off]"
        } else {
            ""
        };
        out += &format!("\nArguments:\n  <{value}>  {values}\n");
    }
    out += "\nOptions:\n";
    out += match entry {
        None => "  -h, --help     Print help\n  -V, --version  Print version",
        Some(_) => "  -h, --help  Print help",
    };
    out
}

/// Report a mistake on the command line and end, as clap did.
fn wrong(message: String, usage: Option<String>) -> ! {
    let usage = usage.map(|u| format!("Usage: {u}\n\n")).unwrap_or_default();
    eprintln!("error: {message}\n\n{usage}For more information, try '--help'.");
    quit(2)
}

fn say(text: &str) -> ! {
    println!("{text}");
    quit(0)
}

/// The names of the command and its subcommand, and the value it takes. `None` starts the app.
/// Help, the version and mistakes are printed here, and end the program.
fn parse(args: impl Iterator<Item = OsString>) -> Option<(Vec<&'static str>, OsString)> {
    let (mut path, mut entry, mut value) = (Vec::new(), None::<Entry>, None);
    let mut plain = false;
    let mut args = args.peekable();
    while let Some(arg) = args.next() {
        let text = arg.to_string_lossy().into_owned();
        let option = !plain && text.starts_with('-');
        if option && text == "--" {
            plain = true;
            continue;
        }
        if option && ["-h", "--help"].contains(&text.as_str()) {
            say(&help(&path, entry));
        }
        if option && entry.is_none() && ["-V", "--version"].contains(&text.as_str()) {
            say(concat!("localwhisper ", env!("CARGO_PKG_VERSION")));
        }
        let Some(list) = commands(entry) else {
            // A command and the one value it takes.
            let takes = entry.map_or("", |e| e.1);
            if takes.is_empty() || value.is_some() || option {
                let tip = match option && !takes.is_empty() && value.is_none() {
                    true => format!("\n\n  tip: to pass '{text}' as a value, use '-- {text}'"),
                    false => String::new(),
                };
                wrong(
                    format!("unexpected argument '{text}' found{tip}"),
                    Some(usage(&path, entry)),
                );
            }
            if takes == "STATE" && text != "on" && text != "off" {
                wrong(
                    format!("invalid value '{text}' for '<STATE>'\n  [possible values: on, off]"),
                    None,
                );
            }
            value = Some(arg);
            continue;
        };
        if option {
            wrong(
                format!("unexpected argument '{text}' found"),
                Some(usage(&path, entry)),
            );
        }
        if text == "help" {
            // The help of the command named after it.
            let (mut path, mut entry) = (path, entry);
            for name in args.by_ref() {
                let name = name.to_string_lossy();
                let found = commands(entry).and_then(|l| l.iter().find(|e| e.0 == name));
                let Some(found) = found else {
                    wrong(
                        format!("unrecognized subcommand '{name}'"),
                        Some(usage(&path, entry)),
                    );
                };
                path.push(found.0);
                entry = Some(*found);
            }
            say(&help(&path, entry));
        }
        let Some(found) = list.iter().find(|e| e.0 == text) else {
            let names = list.iter().chain([&HELP]).filter(|e| e.0 != HIDDEN);
            let tip = names
                .map(|e| (distance(&text, e.0), e.0))
                .filter(|&(d, name)| d <= (name.len() / 3).max(1))
                .min()
                .map(|(_, name)| format!("\n\n  tip: a similar subcommand exists: '{name}'"))
                .unwrap_or_default();
            wrong(
                format!("unrecognized subcommand '{text}'{tip}"),
                Some(usage(&path, entry)),
            );
        };
        path.push(found.0);
        entry = Some(*found);
    }
    if let Some((_, takes, _)) = entry.filter(|e| !e.1.is_empty() && value.is_none()) {
        let message = format!("the following required arguments were not provided:\n  <{takes}>");
        wrong(message, Some(usage(&path, entry)));
    }
    (!path.is_empty()).then(|| (path, value.unwrap_or_default()))
}

/// How many letters to add, remove, change or swap to turn one name into the other.
fn distance(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut d: Vec<Vec<usize>> = (0..=a.len()).map(|i| vec![i; b.len() + 1]).collect();
    for (j, cell) in d[0].iter_mut().enumerate() {
        *cell = j;
    }
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            let change = d[i - 1][j - 1] + usize::from(a[i - 1] != b[j - 1]);
            d[i][j] = change.min(d[i - 1][j] + 1).min(d[i][j - 1] + 1);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                d[i][j] = d[i][j].min(d[i - 2][j - 2] + 1);
            }
        }
    }
    d[a.len()][b.len()]
}

enum ModelCommand {
    Use { file: String },
    Add { source: PathBuf },
    Check,
    Update,
}

fn main() {
    if let Err(e) = run() {
        eprintln!("{e:#}");
        quit(1);
    }
    quit(0);
}

/// End the process at once. The usual way first runs the graphics driver's cleanup, which crashes
/// if one of its threads, or one of ours, is still drawing or compiling.
fn quit(code: i32) -> ! {
    let _ = std::io::stdout().flush();
    #[cfg(windows)]
    windows::end(code);
    // SAFETY: takes no pointers and does not return.
    #[cfg(target_os = "linux")]
    unsafe {
        libc::_exit(code)
    }
}

fn run() -> Result<()> {
    #[cfg(windows)]
    if std::env::args_os().len() > 1 {
        windows::use_terminal();
    }
    let Some((command, value)) = parse(std::env::args_os().skip(1)) else {
        if !supervisor::is_child() {
            quit(supervisor::run()?);
        }
        // Started at login there is no terminal to read an error from.
        return config::load()
            .and_then(daemon::run)
            .inspect_err(|e| daemon::notify("LocalWhisper did not start", &format!("{e:#}")));
    };
    let text = || {
        let text = value.clone().into_string();
        text.map_err(|_| anyhow!("invalid UTF-8 was detected in an argument"))
    };
    match command[..] {
        [
            name @ ("toggle" | "start" | "stop" | "cancel" | "status" | "settings" | "reload"
            | "quit"),
        ] => tell(name),
        ["settings-window"] => settings::run(),
        ["last"] => {
            println!("{}", history::last()?);
            Ok(())
        }
        ["devices"] => {
            for name in audio::input_names()? {
                println!("{name}");
            }
            Ok(())
        }
        ["models"] => model_command(None),
        ["models", "use"] => model_command(Some(ModelCommand::Use { file: text()? })),
        ["models", "add"] => model_command(Some(ModelCommand::Add {
            source: value.into(),
        })),
        ["models", "check"] => model_command(Some(ModelCommand::Check)),
        ["models", "update"] => model_command(Some(ModelCommand::Update)),
        ["transcribe"] => {
            let audio = audio::read_wav(&PathBuf::from(value))?;
            let (heard, text) = worker::transcribe_file(&config::load()?, &audio)?;
            eprintln!("heard: {}", heard.trim());
            println!("{text}");
            Ok(())
        }
        ["simulate"] => tell(&format!("simulate {}", text()?.replace('\n', " "))),
        ["autostart"] => {
            autostart::set(value == "on")?;
            match autostart::enabled() {
                true => println!(
                    "LocalWhisper will start at login (turn it on again if you move the folder)"
                ),
                false => println!("LocalWhisper will not start at login"),
            }
            Ok(())
        }
        _ => unreachable!("every command is handled"),
    }
}

fn tell(command: &str) -> Result<()> {
    // Windows trusts this process with that, because the user has just started it.
    #[cfg(windows)]
    if command == "settings" {
        windows::let_come_forward(u32::MAX);
    }
    match daemon::send(command)?.as_str() {
        "" | "ok" => {}
        answer => println!("{answer}"),
    }
    Ok(())
}

fn model_command(action: Option<ModelCommand>) -> Result<()> {
    match action {
        None => {
            let cfg = config::load()?;
            for m in models::choices() {
                let active = [&cfg.model.file, &cfg.text.model].contains(&&m.file);
                let mark = if active { "*" } else { " " };
                let have = if m.installed() {
                    "installed"
                } else {
                    "not downloaded"
                };
                println!("{mark} {:<40} {:<62} {have}", m.file, m.label());
            }
        }
        Some(ModelCommand::Use { file }) => {
            if daemon::running() {
                return tell(&format!("model {file}"));
            }
            config::load()?;
            let chosen = models::find(&file)?;
            let setting = match chosen.kind() {
                Some(models::Kind::Voice) => "model.file",
                Some(models::Kind::Text) => "text.model",
                None => anyhow::bail!("{file} is not a voice or text model"),
            };
            for model in [models::find(models::VAD_FILE)?, chosen] {
                if !model.installed() {
                    fetch(&model)?;
                }
            }
            config::save(setting, file.as_str())?;
            println!("now using {file}");
        }
        Some(ModelCommand::Add { source }) => {
            let name = source.to_str().filter(|name| hub::is_name(name));
            let model = match name.filter(|_| !source.exists()) {
                None => models::add(&source, None)?,
                Some(name) => {
                    let mut offer = hub::look(name, None)?;
                    println!("from {}", offer.repo);
                    for (i, model) in offer.files.iter().enumerate() {
                        let mark = if i == offer.best { "*" } else { " " };
                        println!("{mark} {}", model.source());
                    }
                    let model = offer.files.swap_remove(offer.best);
                    if daemon::running() {
                        let model = serde_json::to_string(&model)?;
                        return tell(&format!("download {model}"));
                    }
                    if !model.installed() {
                        fetch(&model)?;
                    }
                    models::find(&model.file)?
                }
            };
            println!("added {}", model.label());
            return model_command(Some(ModelCommand::Use { file: model.file }));
        }
        Some(ModelCommand::Check) => {
            let found = models::check_updates()?;
            for m in &found.changed {
                println!("update available: {}", m.label());
            }
            if found.changed.is_empty() {
                println!("your models are the latest versions");
            }
        }
        Some(ModelCommand::Update) => {
            let found = models::check_updates()?;
            if found.changed.is_empty() {
                println!("your models are the latest versions");
            }
            for m in &found.changed {
                fetch(m)?;
            }
            if !found.changed.is_empty() && daemon::running() {
                return tell("reload");
            }
        }
    }
    Ok(())
}

fn fetch(model: &models::Model) -> Result<()> {
    let mut last = u64::MAX;
    models::download(model, &AtomicBool::new(false), |done, total| {
        let percent = done * 100 / total.max(1);
        if percent != last {
            last = percent;
            eprint!("\rdownloading {}: {percent}%", model.label());
            let _ = std::io::stderr().flush();
        }
    })?;
    eprintln!();
    Ok(())
}
