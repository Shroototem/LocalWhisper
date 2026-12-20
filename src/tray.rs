//! Tray icon: status at a glance, and the way to the settings window.

use crate::icon::{self, Look};
use ksni::blocking::{Handle, TrayMethods};
use ksni::menu::{MenuItem, StandardItem};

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
        activate: Box::new(move |tray: &mut Tray| {
            let action = match action {
                Action::Settings(_) => Action::Settings(ksni::current_xdg_activation_token()),
                ref other => other.clone(),
            };
            (tray.send)(action)
        }),
        ..Default::default()
    }
    .into()
}

impl ksni::Tray for Tray {
    /// A left click opens the menu, just like a right click.
    const MENU_ON_ACTIVATE: bool = true;

    fn id(&self) -> String {
        "localwhisper".into()
    }

    fn title(&self) -> String {
        "LocalWhisper".into()
    }

    /// Several sizes, so that the panel never has to scale one.
    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        let look = match &self.view.download {
            _ if self.view.recording => Look::Recording,
            Some((_, percent)) => Look::Downloading(*percent),
            None => Look::Ready,
        };
        let pixels = |size| {
            let image = icon::draw(size, look);
            // Not premultiplied here.
            let data = image.data.chunks_exact(4).flat_map(|p| {
                let straight = |c: u8| match p[3] {
                    0 => 0,
                    a => ((u32::from(c) * 255 + u32::from(a) / 2) / u32::from(a)).min(255) as u8,
                };
                [p[3], straight(p[0]), straight(p[1]), straight(p[2])]
            });
            ksni::Icon {
                width: size as i32,
                height: size as i32,
                data: data.collect(),
            }
        };
        [16, 22, 24, 32, 44, 48, 64, 96]
            .into_iter()
            .map(pixels)
            .collect()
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
            title: "LocalWhisper".into(),
            description,
            ..Default::default()
        }
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        let dictate = if self.view.recording {
            "Finish dictation"
        } else {
            "Start dictation"
        };
        vec![
            item("Settings...", "configure", Action::Settings(None)),
            MenuItem::Separator,
            item(dictate, "media-record", Action::Toggle),
            item("Copy last transcript", "edit-copy", Action::CopyLast),
            MenuItem::Separator,
            item("Quit", "application-exit", Action::Quit),
        ]
    }
}
