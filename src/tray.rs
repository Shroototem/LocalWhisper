//! Tray icon: status at a glance, and the way to the settings window.

use crate::icon::Look;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(windows)]
pub use crate::windows::tray::{Icon, start};
#[cfg(target_os = "linux")]
pub use linux::{Icon, start};

#[derive(Clone, Debug)]
pub enum Action {
    Toggle,
    CopyLast,
    /// With what KDE wants to see before it gives the new window the keyboard.
    Settings(Option<String>),
    Quit,
}

#[derive(Clone, Default, PartialEq, Debug)]
pub struct View {
    pub recording: bool,
    pub busy: bool,
    pub hotkey: String,
    /// Label and percentage of the running download.
    pub download: Option<(String, u8)>,
}

impl View {
    pub fn look(&self) -> Look {
        match &self.download {
            _ if self.recording => Look::Recording,
            Some((_, percent)) => Look::Downloading(*percent),
            None => Look::Ready,
        }
    }

    /// What it says when the mouse is on it.
    pub fn tip(&self) -> String {
        match &self.download {
            Some((label, percent)) => format!("Downloading {label}: {percent}%"),
            None if self.recording => "Listening".into(),
            None if self.busy => "Working".into(),
            None => format!("Hold {} and speak", self.hotkey),
        }
    }

    /// `None` is a line between entries.
    pub fn menu(&self) -> [Option<(&'static str, Action)>; 6] {
        let dictate = if self.recording {
            "Finish dictation"
        } else {
            "Start dictation"
        };
        [
            Some(("Settings...", Action::Settings(None))),
            None,
            Some((dictate, Action::Toggle)),
            Some(("Copy last transcript", Action::CopyLast)),
            None,
            Some(("Quit", Action::Quit)),
        ]
    }
}
