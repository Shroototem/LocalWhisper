mod audio;
mod autostart;
mod capture;
mod config;
mod convert;
mod daemon;
mod editor;
mod gguf;
mod history;
mod hotkey;
mod hub;
mod icon;
mod insert;
mod keys;
mod look;
mod models;
mod overlay;
mod paths;
mod pick;
mod settings;
mod stt;
mod supervisor;
mod text;
mod tray;
mod worker;

use anyhow::Result;
use clap::{Parser, Subcommand};
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

/// Private voice typing for any window. Run without a command to start the app.
#[derive(Parser)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Start dictating, or finish and insert the text
    Toggle,
    /// Start dictating hands-free
    Start,
    /// Finish and insert the text
    Stop,
    /// Throw the current recording away
    Cancel,
    /// Show what the running app is doing
    Status,
    /// Open the settings window
    Settings,
    /// The window itself, started by the running app
    #[command(hide = true)]
    SettingsWindow,
    /// Apply config.toml after editing it by hand
    Reload,
    /// Stop the running app
    Quit,
    /// Print the last transcript
    Last,
    /// List microphones
    Devices,
    /// List, switch, or update models
    Models {
        #[command(subcommand)]
        action: Option<ModelCommand>,
    },
    /// Transcribe a 16 kHz WAV file and print the text
    Transcribe { file: PathBuf },
    /// Insert text as if you had said it, to try out spoken corrections
    Simulate { text: String },
    /// Start the app at login
    Autostart {
        #[arg(value_parser = ["on", "off"])]
        state: String,
    },
}

#[derive(Subcommand)]
enum ModelCommand {
    /// Use a model, downloading it first if needed
    Use { file: String },
    /// Use a model of your own: a GGUF, safetensors or whisper.cpp (.bin) file, or the name of a
    /// model on Hugging Face, such as nvidia/parakeet-tdt-0.6b-v3
    Add { source: PathBuf },
    /// Ask Hugging Face whether newer versions exist
    Check,
    /// Check, then download newer versions of the installed models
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
    use std::io::Write;
    let _ = std::io::stdout().flush();
    // SAFETY: takes no pointers and does not return.
    unsafe { libc::_exit(code) }
}

fn run() -> Result<()> {
    let Some(command) = Cli::parse().command else {
        if !supervisor::is_child() {
            quit(supervisor::run()?);
        }
        // Started at login there is no terminal to read an error from.
        return config::load()
            .and_then(daemon::run)
            .inspect_err(|e| daemon::notify("LocalWhisper did not start", &format!("{e:#}")));
    };
    match command {
        Command::Toggle => tell("toggle"),
        Command::Start => tell("start"),
        Command::Stop => tell("stop"),
        Command::Cancel => tell("cancel"),
        Command::Status => tell("status"),
        Command::Settings => tell("settings"),
        Command::SettingsWindow => settings::run(),
        Command::Reload => tell("reload"),
        Command::Quit => tell("quit"),
        Command::Last => {
            println!("{}", history::last()?);
            Ok(())
        }
        Command::Devices => {
            for name in audio::input_names()? {
                println!("{name}");
            }
            Ok(())
        }
        Command::Models { action } => model_command(action),
        Command::Transcribe { file } => {
            let audio = audio::read_wav(&file)?;
            let (heard, text) = worker::transcribe_file(&config::load()?, &audio)?;
            eprintln!("heard: {}", heard.trim());
            println!("{text}");
            Ok(())
        }
        Command::Simulate { text } => tell(&format!("simulate {}", text.replace('\n', " "))),
        Command::Autostart { state } => {
            autostart::set(state == "on")?;
            match autostart::enabled() {
                true => println!(
                    "LocalWhisper will start at login (turn it on again if you move the folder)"
                ),
                false => println!("LocalWhisper will not start at login"),
            }
            Ok(())
        }
    }
}

fn tell(command: &str) -> Result<()> {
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
                None => models::add(&source)?,
                Some(name) => {
                    let mut offer = hub::look(name)?;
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
            for m in &found.new {
                println!(
                    "new model: {} (localwhisper models use {})",
                    m.label(),
                    m.file
                );
            }
            if found.changed.is_empty() && found.new.is_empty() {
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
