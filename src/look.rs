//! How the settings window looks: colours, font, and the few widgets the toolkit lacks.

use crate::desktop;
use eframe::egui::{
    self, Align, Color32, Context, CornerRadius, CursorIcon, FontData, FontDefinitions, FontFamily,
    FontId, Frame, Layout, Margin, Response, RichText, Role, Sense, Stroke, TextStyle, Ui, Visuals,
    WidgetInfo, pos2, style::ScrollStyle, vec2,
};
use std::sync::Arc;

#[derive(Clone, Copy)]
pub struct Palette {
    pub back: Color32,
    pub side: Color32,
    pub card: Color32,
    pub field: Color32,
    pub hover: Color32,
    pub line: Color32,
    pub text: Color32,
    pub weak: Color32,
    pub accent: Color32,
    pub on_accent: Color32,
    pub danger: Color32,
}

const fn gray(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

/// Follow the desktop: light or dark, its accent colour, its font.
pub fn apply(ctx: &Context) -> Palette {
    let light = desktop::light();
    let accent = desktop::accent().map_or(gray(0x4c8df6), |[r, g, b]| Color32::from_rgb(r, g, b));
    let luminance = 0.299 * f32::from(accent.r())
        + 0.587 * f32::from(accent.g())
        + 0.114 * f32::from(accent.b());
    let on_accent = if luminance > 140.0 {
        gray(0x101114)
    } else {
        Color32::WHITE
    };
    let p = if light {
        Palette {
            back: gray(0xf5f6f8),
            side: gray(0xebedf0),
            card: gray(0xffffff),
            field: gray(0xf0f1f4),
            hover: gray(0xe4e6eb),
            line: gray(0xe1e3e8),
            text: gray(0x1c1e22),
            weak: gray(0x626873),
            accent,
            on_accent,
            danger: gray(0xc93434),
        }
    } else {
        Palette {
            back: gray(0x17181b),
            side: gray(0x111214),
            card: gray(0x202226),
            field: gray(0x2c2f34),
            hover: gray(0x383b42),
            line: gray(0x2c2f34),
            text: gray(0xeceef1),
            weak: gray(0x9a9fa9),
            accent,
            on_accent,
            danger: gray(0xff7b72),
        }
    };
    ctx.set_fonts(fonts());
    let theme = if light {
        egui::Theme::Light
    } else {
        egui::Theme::Dark
    };
    ctx.set_theme(theme);
    ctx.style_mut_of(theme, |style| {
        style.visuals = visuals(light, p);
        style.spacing.item_spacing = vec2(8.0, 8.0);
        style.spacing.button_padding = vec2(12.0, 6.0);
        style.spacing.interact_size = vec2(40.0, 30.0);
        style.spacing.menu_margin = Margin::same(6);
        style.interaction.selectable_labels = false;
        style.spacing.scroll = scroll_bar(14.0);
        let sizes = [
            (TextStyle::Body, 14.0),
            (TextStyle::Button, 14.0),
            (TextStyle::Small, 12.5),
            (TextStyle::Heading, 21.0),
        ];
        for (kind, size) in sizes {
            style.text_styles.insert(kind, FontId::proportional(size));
        }
    });
    p
}

/// There whenever something is out of sight, in the middle of a strip of its own, this wide.
pub fn scroll_bar(strip: f32) -> ScrollStyle {
    let width = 6.0;
    ScrollStyle {
        bar_width: width,
        floating_width: width,
        floating_allocated_width: strip,
        bar_outer_margin: (strip - width) / 2.0,
        handle_min_length: 30.0,
        dormant_handle_opacity: 0.35,
        active_handle_opacity: 0.35,
        interact_handle_opacity: 0.6,
        active_background_opacity: 0.0,
        interact_background_opacity: 0.0,
        ..ScrollStyle::floating()
    }
}

fn visuals(light: bool, p: Palette) -> Visuals {
    let mut v = if light {
        Visuals::light()
    } else {
        Visuals::dark()
    };
    let round = CornerRadius::same(8);
    v.panel_fill = p.back;
    v.window_fill = p.card;
    v.window_stroke = Stroke::new(1.0, p.hover);
    v.window_corner_radius = CornerRadius::same(10);
    v.menu_corner_radius = CornerRadius::same(10);
    v.extreme_bg_color = p.field;
    v.text_edit_bg_color = Some(p.field);
    v.weak_text_color = Some(p.weak);
    v.error_fg_color = p.danger;
    v.selection.bg_fill = p.accent;
    v.selection.stroke = Stroke::new(1.0, p.on_accent);
    let w = &mut v.widgets;
    for (state, fill, line) in [
        (&mut w.noninteractive, p.card, p.line),
        (&mut w.inactive, p.field, Color32::TRANSPARENT),
        (&mut w.hovered, p.hover, Color32::TRANSPARENT),
        (&mut w.active, p.hover, p.accent),
        (&mut w.open, p.hover, Color32::TRANSPARENT),
    ] {
        state.bg_fill = fill;
        state.weak_bg_fill = fill;
        state.bg_stroke = Stroke::new(1.0, line);
        state.fg_stroke = Stroke::new(1.0, p.text);
        state.corner_radius = round;
        state.expansion = 0.0;
    }
    v
}

/// The font of the desktop, then the built-in one, for what the first one lacks.
fn fonts() -> FontDefinitions {
    let mut fonts = FontDefinitions::empty();
    let mut names = Vec::new();
    match desktop::font() {
        Ok((data, index)) => {
            let mut font = FontData::from_owned(data);
            font.index = index;
            fonts.font_data.insert("system".into(), Arc::new(font));
            names.push("system".to_string());
        }
        Err(e) => eprintln!("using the built-in font: {e:#}"),
    }
    let built_in = FontData::from_static(epaint_default_fonts::UBUNTU_LIGHT);
    fonts
        .font_data
        .insert("built-in".into(), Arc::new(built_in));
    names.push("built-in".into());
    for family in [FontFamily::Proportional, FontFamily::Monospace] {
        fonts.families.insert(family, names.clone());
    }
    fonts
}

/// A group of rows on a rounded background.
pub struct Card<'a> {
    pub ui: &'a mut Ui,
    palette: Palette,
    empty: bool,
}

pub fn card(ui: &mut Ui, palette: Palette, add: impl FnOnce(&mut Card)) {
    Frame::new()
        .fill(palette.card)
        .stroke(Stroke::new(1.0, palette.line))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::symmetric(16, 4))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.0;
            add(&mut Card {
                ui,
                palette,
                empty: true,
            });
        });
    ui.add_space(4.0);
}

impl Card<'_> {
    fn line(&mut self) {
        if !std::mem::take(&mut self.empty) {
            let (rect, _) = self
                .ui
                .allocate_exact_size(vec2(self.ui.available_width(), 1.0), Sense::hover());
            self.ui.painter().rect_filled(rect, 0.0, self.palette.line);
        }
    }

    /// Title and explanation on the left, the control on the right.
    pub fn row(&mut self, title: &str, hint: &str, add: impl FnOnce(&mut Ui)) {
        self.line();
        let weak = self.palette.weak;
        self.ui.horizontal(|ui| {
            ui.set_min_height(52.0);
            let width = ui.available_width() * 0.56;
            ui.allocate_ui_with_layout(
                vec2(width, 52.0),
                Layout::top_down(Align::Min).with_main_align(Align::Center),
                |ui| {
                    ui.set_width(width);
                    let lines = if hint.is_empty() { 1.0 } else { 2.0 };
                    ui.add_space((52.0 - lines * 19.0) / 2.0);
                    ui.add(egui::Label::new(title).truncate());
                    if !hint.is_empty() {
                        let hint = RichText::new(hint).small().color(weak);
                        ui.add(egui::Label::new(hint).truncate());
                    }
                },
            );
            ui.with_layout(Layout::right_to_left(Align::Center), add);
        });
    }

    pub fn switch(&mut self, title: &str, hint: &str, on: &mut bool) {
        let palette = self.palette;
        self.row(title, hint, |ui| {
            switch(ui, palette, title, on);
        });
    }

    /// Anything else, over the whole width.
    pub fn wide(&mut self, add: impl FnOnce(&mut Ui)) {
        self.line();
        self.ui.add_space(12.0);
        self.ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = 8.0;
            add(ui);
        });
        self.ui.add_space(12.0);
    }
}

pub fn switch(ui: &mut Ui, p: Palette, label: &str, on: &mut bool) -> Response {
    let (rect, mut response) = ui.allocate_exact_size(vec2(40.0, 22.0), Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    response.widget_info(|| WidgetInfo::selected(Role::CheckBox, true, *on, label));
    let t = ui.ctx().animate_bool_responsive(response.id, *on);
    let off = if response.hovered() {
        p.weak
    } else {
        p.hover.lerp_to_gamma(p.weak, 0.35)
    };
    let painter = ui.painter();
    painter.rect_filled(rect, 11.0, off.lerp_to_gamma(p.accent, t));
    let x = egui::lerp(rect.left() + 11.0..=rect.right() - 11.0, t);
    let knob = Color32::WHITE.lerp_to_gamma(p.on_accent, t);
    painter.circle_filled(pos2(x, rect.center().y), 7.5, knob);
    if response.has_focus() {
        let ring = Stroke::new(1.5, p.text);
        painter.rect_stroke(rect.expand(2.0), 13.0, ring, egui::StrokeKind::Outside);
    }
    response.on_hover_cursor(CursorIcon::PointingHand)
}

/// A button with a trash can. The fonts have no such sign.
pub fn trash(ui: &mut Ui, p: Palette, enabled: bool) -> Response {
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let button = ui.add_enabled_ui(enabled, |ui| {
        ui.allocate_exact_size(vec2(30.0, 30.0), sense)
    });
    let (rect, response) = button.inner;
    response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, "Delete"));
    let color = match (enabled, response.hovered() || response.has_focus()) {
        (false, _) => p.weak.gamma_multiply(0.4),
        (true, false) => p.weak,
        (true, true) => {
            ui.painter().rect_filled(rect, 8.0, p.hover);
            p.danger
        }
    };
    let at = |x: f32, y: f32| rect.center() + vec2(x, y);
    for line in [
        vec![at(-6.5, -4.5), at(6.5, -4.5)],
        vec![at(-2.5, -4.5), at(-2.5, -7.0), at(2.5, -7.0), at(2.5, -4.5)],
        vec![at(-5.0, -4.5), at(-4.2, 7.0), at(4.2, 7.0), at(5.0, -4.5)],
        vec![at(-1.6, -1.5), at(-1.4, 4.0)],
        vec![at(1.6, -1.5), at(1.4, 4.0)],
    ] {
        ui.painter().line(line, Stroke::new(1.3, color));
    }
    response
}

/// One entry of the list on the left.
pub fn tab(ui: &mut Ui, p: Palette, name: &str, chosen: bool) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::click());
    response.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, chosen, name));
    let (fill, text) = match (chosen, response.hovered() || response.has_focus()) {
        (true, _) => (p.accent, p.on_accent),
        (false, true) => (p.card, p.text),
        (false, false) => (Color32::TRANSPARENT, p.weak),
    };
    let painter = ui.painter();
    painter.rect_filled(rect, 8.0, fill);
    painter.text(
        rect.left_center() + vec2(12.0, 0.0),
        egui::Align2::LEFT_CENTER,
        name,
        FontId::proportional(14.0),
        text,
    );
    response.on_hover_cursor(CursorIcon::PointingHand).clicked()
}
