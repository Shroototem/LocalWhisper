//! The tray icon of KDE and other Linux desktops.

use super::{Action, View};
use crate::icon;
use ksni::blocking::{Handle, TrayMethods};
use ksni::menu::{MenuItem, StandardItem};

struct Tray {
    view: View,
    send: Box<dyn Fn(Action) + Send>,
}

pub struct Icon(Handle<Tray>);

pub fn start(view: View, send: impl Fn(Action) + Send + 'static) -> Option<Icon> {
    let tray = Tray {
        view,
        send: Box::new(send),
    };
    // At login the panel may start after this. Then the icon appears as soon as there is one.
    tray.assume_sni_available(true)
        .spawn()
        .inspect_err(|e| eprintln!("tray icon unavailable: {e}"))
        .ok()
        .map(Icon)
}

impl Icon {
    pub fn show(&self, view: View) {
        self.0.update(move |tray| tray.view = view);
    }
}

fn item(label: &str, action: Action) -> MenuItem<Tray> {
    let icon = match action {
        Action::Toggle => "media-record",
        Action::CopyLast => "edit-copy",
        Action::Settings(_) => "configure",
        Action::Quit => "application-exit",
    };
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
        let look = self.view.look();
        let pixels = |size| {
            let image = icon::draw(size, look);
            let argb = image.straight().flat_map(|[r, g, b, a]| [a, r, g, b]);
            ksni::Icon {
                width: size as i32,
                height: size as i32,
                data: argb.collect(),
            }
        };
        [16, 22, 24, 32, 44, 48, 64, 96]
            .into_iter()
            .map(pixels)
            .collect()
    }

    fn tool_tip(&self) -> ksni::ToolTip {
        ksni::ToolTip {
            title: "LocalWhisper".into(),
            description: self.view.tip(),
            ..Default::default()
        }
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        let entry = |entry: Option<(&str, Action)>| match entry {
            Some((label, action)) => item(label, action),
            None => MenuItem::Separator,
        };
        self.view.menu().into_iter().map(entry).collect()
    }
}
