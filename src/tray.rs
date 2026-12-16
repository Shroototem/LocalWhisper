//! Tray icon: status at a glance, and the way to the settings window.

use ksni::blocking::{Handle, TrayMethods};
use ksni::menu::{MenuItem, StandardItem};

#[derive(Clone, Copy, Debug)]
pub enum Action {
    Toggle,
    CopyLast,
    Settings,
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

pub struct Tray {
    view: View,
    send: Box<dyn Fn(Action) + Send>,
}

pub fn start(view: View, send: impl Fn(Action) + Send + 'static) -> Option<Handle<Tray>> {
    Tray {
        view,
        send: Box::new(send),
    }
    .spawn()
    .inspect_err(|e| eprintln!("tray icon unavailable: {e}"))
    .ok()
}

impl Tray {
    pub fn set(&mut self, view: View) {
        self.view = view;
    }
}

fn item(label: &str, icon: &str, action: Action) -> MenuItem<Tray> {
    StandardItem {
        label: label.into(),
        icon_name: icon.into(),
        activate: Box::new(move |tray: &mut Tray| (tray.send)(action)),
        ..Default::default()
    }
    .into()
}

impl ksni::Tray for Tray {
    fn id(&self) -> String {
        "whisperstt".into()
    }

    fn title(&self) -> String {
        "WhisperSTT".into()
    }

    fn icon_name(&self) -> String {
        if self.view.recording {
            "media-record"
        } else if self.view.download.is_some() {
            "download"
        } else {
            "audio-input-microphone-symbolic"
        }
        .into()
    }

    fn tool_tip(&self) -> ksni::ToolTip {
        let v = &self.view;
        let description = match &v.download {
            Some((label, percent)) => format!("Downloading {label}: {percent}%"),
            None if v.recording => "Listening".into(),
            None if v.busy => "Working".into(),
            None => format!("Hold {} and speak", v.hotkey),
        };
        ksni::ToolTip {
            title: "WhisperSTT".into(),
            description,
            ..Default::default()
        }
    }

    /// Left click starts or finishes a dictation.
    fn activate(&mut self, _: i32, _: i32) {
        (self.send)(Action::Toggle);
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        let dictate = if self.view.recording {
            "Finish dictation"
        } else {
            "Start dictation"
        };
        vec![
            item(dictate, "media-record", Action::Toggle),
            item("Copy last transcript", "edit-copy", Action::CopyLast),
            MenuItem::Separator,
            item("Settings...", "configure", Action::Settings),
            item("Quit", "application-exit", Action::Quit),
        ]
    }
}
