//! Design system: tokens, colour roles, styling, icons and small reusable components.

use crate::features::ToastKind;
use egui::text::{LayoutJob, TextWrapping};
use egui::{pos2, vec2, Color32, CornerRadius, FontId, Id, Rect, RichText, Sense, Stroke, StrokeKind, Ui};

/// Every size, radius and type step in the app comes from here.
pub mod tokens {
    pub const SPACE_2: f32 = 8.0;
    pub const SPACE_4: f32 = 16.0;

    pub const RADIUS_SM: u8 = 4;
    pub const RADIUS_MD: u8 = 6;
    pub const RADIUS_LG: u8 = 10;

    pub const TEXT_CAPTION: f32 = 11.0;
    pub const TEXT_SMALL: f32 = 12.0;
    pub const TEXT_BODY: f32 = 13.0;
    pub const TEXT_LABEL: f32 = 13.5;
    pub const TEXT_TITLE: f32 = 15.0;
    pub const TEXT_H2: f32 = 18.0;
    pub const TEXT_H1: f32 = 22.0;

    pub const TOOLBAR_H: f32 = 36.0;
    pub const STATUS_H: f32 = 34.0;
    pub const SIDEBAR_W: f32 = 212.0;
    pub const ROW_H: f32 = 43.0;
    pub const ROW_H_COMPACT: f32 = 34.0;
    pub const NAV_ITEM_H: f32 = 28.0;
}

/// Colour roles. `contrast_tests` measures the text colours against the surfaces (4.5:1).
#[derive(Clone, Copy)]
pub struct Pal {
    pub dark: bool,
    pub bg: Color32,
    pub sidebar: Color32,
    pub bar: Color32,
    pub bar_line: Color32,
    pub card: Color32,
    pub card_sel: Color32,
    pub hover: Color32,
    pub border: Color32,
    pub text: Color32,
    pub sub: Color32,
    pub faint: Color32,
    pub accent: Color32,
    pub accent_text: Color32,
    pub field: Color32,
    pub field_border: Color32,
    pub success: Color32,
    pub warning: Color32,
    pub danger: Color32,
    pub violet: Color32,
    /// Fill behind white text (buttons, badges).
    pub button: Color32,
    pub track: Color32,
}

pub fn pal(dark: bool) -> Pal {
    if dark {
        Pal {
            dark,
            bg: Color32::from_rgb(25, 26, 29),
            sidebar: Color32::from_rgb(31, 32, 36),
            bar: Color32::from_rgb(36, 37, 41),
            bar_line: Color32::from_rgb(16, 16, 18),
            card: Color32::from_rgb(38, 40, 45),
            card_sel: Color32::from_rgb(30, 52, 86),
            hover: Color32::from_rgb(46, 48, 54),
            border: Color32::from_rgb(54, 57, 64),
            text: Color32::from_rgb(236, 237, 240),
            sub: Color32::from_rgb(166, 170, 180),
            faint: Color32::from_rgb(150, 154, 164),
            accent: Color32::from_rgb(64, 150, 255),
            accent_text: Color32::from_rgb(120, 182, 255),
            field: Color32::from_rgb(22, 23, 26),
            field_border: Color32::from_rgb(66, 69, 77),
            success: Color32::from_rgb(70, 196, 128),
            warning: Color32::from_rgb(240, 176, 64),
            danger: Color32::from_rgb(255, 120, 112),
            violet: Color32::from_rgb(184, 150, 248),
            button: Color32::from_rgb(24, 108, 224),
            track: Color32::from_rgb(58, 61, 68),
        }
    } else {
        Pal {
            dark,
            bg: Color32::from_rgb(233, 236, 241),
            sidebar: Color32::from_rgb(242, 243, 246),
            bar: Color32::from_rgb(227, 227, 227),
            bar_line: Color32::from_rgb(198, 198, 200),
            card: Color32::WHITE,
            card_sel: Color32::from_rgb(226, 238, 255),
            hover: Color32::from_rgb(226, 229, 235),
            border: Color32::from_rgb(214, 217, 223),
            text: Color32::from_rgb(24, 25, 28),
            sub: Color32::from_rgb(92, 96, 106),
            faint: Color32::from_rgb(96, 100, 110),
            accent: Color32::from_rgb(10, 112, 245),
            accent_text: Color32::from_rgb(8, 92, 208),
            field: Color32::WHITE,
            field_border: Color32::from_rgb(190, 193, 199),
            success: Color32::from_rgb(14, 112, 64),
            warning: Color32::from_rgb(140, 82, 0),
            danger: Color32::from_rgb(190, 38, 30),
            violet: Color32::from_rgb(116, 62, 190),
            button: Color32::from_rgb(10, 108, 236),
            track: Color32::from_rgb(222, 225, 231),
        }
    }
}

impl Pal {
    pub fn kind_color(&self, k: ToastKind) -> Color32 {
        match k {
            ToastKind::Info => self.accent,
            ToastKind::Success => self.success,
            ToastKind::Warning => self.warning,
            ToastKind::Error => self.danger,
        }
    }
}

pub fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    for c in [
        "/System/Library/Fonts/SFNS.ttf",
        "/System/Library/Fonts/HelveticaNeue.ttc",
        "/System/Library/Fonts/Helvetica.ttc",
        "C:\\Windows\\Fonts\\segoeui.ttf",
    ] {
        if let Ok(bytes) = std::fs::read(c) {
            fonts.font_data.insert("system".into(), std::sync::Arc::new(egui::FontData::from_owned(bytes)));
            if let Some(f) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
                f.insert(0, "system".into());
            }
            break;
        }
    }
    ctx.set_fonts(fonts);
}

pub fn apply_style(ctx: &egui::Context, dark: bool, reduce_motion: bool) {
    use tokens::*;
    let p = pal(dark);
    let mut v = if dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    v.panel_fill = p.bg;
    v.window_fill = if dark { Color32::from_rgb(34, 35, 39) } else { Color32::from_rgb(248, 249, 251) };
    v.extreme_bg_color = p.field;
    v.faint_bg_color = p.sidebar;
    v.selection.bg_fill = p.accent.gamma_multiply(0.35);
    v.selection.stroke = Stroke::new(1.5, p.accent);
    v.hyperlink_color = p.accent_text;
    v.window_corner_radius = CornerRadius::same(RADIUS_LG + 2);
    v.menu_corner_radius = CornerRadius::same(RADIUS_LG - 2);
    v.window_stroke = Stroke::new(1.0, p.border);
    v.window_shadow = egui::epaint::Shadow { offset: [0, 8], blur: 28, spread: 0, color: Color32::from_black_alpha(if dark { 110 } else { 40 }) };
    v.popup_shadow = egui::epaint::Shadow { offset: [0, 4], blur: 16, spread: 0, color: Color32::from_black_alpha(if dark { 90 } else { 30 }) };
    for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open, &mut v.widgets.noninteractive] {
        w.corner_radius = CornerRadius::same(RADIUS_MD);
    }
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, p.text);
    v.widgets.inactive.fg_stroke = Stroke::new(1.0, p.text);
    v.widgets.hovered.fg_stroke = Stroke::new(1.0, p.text);
    v.widgets.inactive.weak_bg_fill = if dark { Color32::from_rgb(48, 50, 56) } else { Color32::from_rgb(232, 234, 238) };
    v.widgets.inactive.bg_fill = if dark { Color32::from_rgb(52, 54, 60) } else { Color32::from_rgb(226, 229, 234) };
    v.widgets.hovered.weak_bg_fill = if dark { Color32::from_rgb(58, 61, 68) } else { Color32::from_rgb(220, 224, 231) };
    // A clear ring around whatever has keyboard focus.
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, p.field_border);
    v.widgets.active.bg_stroke = Stroke::new(1.5, p.accent);
    ctx.set_visuals(v);
    ctx.global_style_mut(|s| {
        use egui::TextStyle::*;
        s.text_styles.insert(Body, FontId::proportional(TEXT_BODY + 0.5));
        s.text_styles.insert(Button, FontId::proportional(TEXT_BODY + 0.5));
        s.text_styles.insert(Small, FontId::proportional(TEXT_CAPTION));
        s.text_styles.insert(Heading, FontId::proportional(TEXT_H2));
        s.spacing.item_spacing = vec2(SPACE_2, 6.0);
        s.spacing.button_padding = vec2(10.0, 4.0);
        s.spacing.interact_size.y = 24.0;
        s.animation_time = if reduce_motion { 0.0 } else { 0.12 };
    });
}

pub fn elide(ui: &Ui, text: &str, font: FontId, color: Color32, width: f32) -> std::sync::Arc<egui::Galley> {
    let mut job = LayoutJob::simple_singleline(text.to_string(), font, color);
    job.wrap = TextWrapping { max_width: width.max(10.0), max_rows: 1, break_anywhere: true, overflow_character: Some('…') };
    ui.painter().layout_job(job)
}

/// Give a hand-drawn control a name for screen readers.
pub fn a11y(resp: &egui::Response, label: &str) {
    let l = label.to_string();
    resp.widget_info(move || egui::WidgetInfo::labeled(egui::Role::Button, true, l.clone()));
}

/// Icons share one stroke weight and a 16 px grid inside a 24 px target.
#[derive(Clone, Copy, PartialEq)]
pub enum Glyph {
    Play,
    Pause,
    Menu,
    Folder,
    Retry,
    Info,
    Globe,
    Search,
    Bell,
    Star,
    StarFilled,
    Sidebar,
    Chart,
    Inbox,
    Down,
    Up,
    Clock,
    Check,
    Alert,
    Layers,
    Plus,
    Close,
    Rows,
}

fn star_points(c: egui::Pos2, r: f32) -> Vec<egui::Pos2> {
    (0..10)
        .map(|i| {
            let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
            let rr = if i % 2 == 0 { r } else { r * 0.45 };
            pos2(c.x + rr * a.cos(), c.y + rr * a.sin())
        })
        .collect()
}

pub fn paint_glyph(ui: &Ui, rect: Rect, g: Glyph, color: Color32) {
    let p = ui.painter();
    let c = rect.center();
    let s = Stroke::new(1.5, color);
    match g {
        Glyph::Play => {
            let pts = vec![pos2(c.x - 3.5, c.y - 5.0), pos2(c.x + 5.0, c.y), pos2(c.x - 3.5, c.y + 5.0)];
            p.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        Glyph::Pause => {
            p.rect_filled(Rect::from_center_size(pos2(c.x - 2.5, c.y), vec2(2.6, 10.0)), 1.0, color);
            p.rect_filled(Rect::from_center_size(pos2(c.x + 2.5, c.y), vec2(2.6, 10.0)), 1.0, color);
        }
        Glyph::Menu => {
            for dx in [-5.0, 0.0, 5.0] {
                p.circle_filled(pos2(c.x + dx, c.y), 1.5, color);
            }
        }
        Glyph::Folder => {
            let r = Rect::from_center_size(c + vec2(0.0, 1.0), vec2(13.0, 9.0));
            p.rect_stroke(r, 1.5, s, StrokeKind::Middle);
            p.line_segment([r.left_top(), pos2(r.left() + 5.0, r.top() - 2.0)], s);
            p.line_segment([pos2(r.left() + 5.0, r.top() - 2.0), pos2(r.left() + 6.5, r.top())], s);
        }
        Glyph::Globe => {
            let r = 7.0;
            p.circle_stroke(c, r, Stroke::new(1.4, color));
            p.line_segment([pos2(c.x - r, c.y), pos2(c.x + r, c.y)], Stroke::new(1.1, color));
            let meridian: Vec<_> = (0..=16)
                .map(|i| {
                    let a = std::f32::consts::PI * (i as f32 / 16.0 - 0.5);
                    pos2(c.x + 3.2 * a.cos(), c.y + r * a.sin())
                })
                .collect();
            let mirror: Vec<_> = meridian.iter().map(|q| pos2(2.0 * c.x - q.x, q.y)).collect();
            p.add(egui::Shape::line(meridian, Stroke::new(1.1, color)));
            p.add(egui::Shape::line(mirror, Stroke::new(1.1, color)));
        }
        Glyph::Info => {
            p.circle_stroke(c, 6.5, Stroke::new(1.3, color));
            p.circle_filled(pos2(c.x, c.y - 3.0), 1.1, color);
            p.line_segment([pos2(c.x, c.y - 0.8), pos2(c.x, c.y + 3.8)], Stroke::new(1.6, color));
        }
        Glyph::Retry => {
            let pts: Vec<_> = (0..=20)
                .map(|i| {
                    let a = -0.6 + i as f32 / 20.0 * 5.0;
                    pos2(c.x + 5.0 * a.cos(), c.y + 5.0 * a.sin())
                })
                .collect();
            p.add(egui::Shape::line(pts, s));
            let a: f32 = -0.6;
            let tip = pos2(c.x + 5.0 * a.cos(), c.y + 5.0 * a.sin());
            p.line_segment([tip, tip + vec2(-3.5, -0.5)], s);
            p.line_segment([tip, tip + vec2(0.5, 3.5)], s);
        }
        Glyph::Search => {
            p.circle_stroke(c + vec2(-1.5, -1.5), 4.8, s);
            p.line_segment([c + vec2(2.0, 2.0), c + vec2(5.5, 5.5)], Stroke::new(1.8, color));
        }
        Glyph::Bell => {
            let pts: Vec<_> = (0..=16)
                .map(|i| {
                    let a = std::f32::consts::PI * (1.0 + i as f32 / 16.0);
                    pos2(c.x + 4.6 * a.cos(), c.y - 1.0 + 4.6 * a.sin())
                })
                .collect();
            p.add(egui::Shape::line(pts, s));
            p.line_segment([pos2(c.x - 4.6, c.y - 1.0), pos2(c.x - 5.6, c.y + 3.5)], s);
            p.line_segment([pos2(c.x + 4.6, c.y - 1.0), pos2(c.x + 5.6, c.y + 3.5)], s);
            p.line_segment([pos2(c.x - 6.2, c.y + 3.5), pos2(c.x + 6.2, c.y + 3.5)], s);
            p.circle_filled(pos2(c.x, c.y + 5.8), 1.4, color);
        }
        Glyph::Star => {
            let mut pts = star_points(c, 6.5);
            pts.push(pts[0]);
            p.add(egui::Shape::line(pts, Stroke::new(1.3, color)));
        }
        Glyph::StarFilled => {
            let pts = star_points(c, 6.5);
            // The star isn't convex, so it's filled as triangles from the centre.
            for i in 0..pts.len() {
                let a = pts[i];
                let b = pts[(i + 1) % pts.len()];
                p.add(egui::Shape::convex_polygon(vec![c, a, b], color, Stroke::NONE));
            }
        }
        Glyph::Sidebar => {
            let r = Rect::from_center_size(c, vec2(14.0, 11.0));
            p.rect_stroke(r, 2.5, s, StrokeKind::Middle);
            p.line_segment([pos2(r.left() + 4.5, r.top()), pos2(r.left() + 4.5, r.bottom())], s);
        }
        Glyph::Chart => {
            for (i, h) in [5.0, 9.0, 7.0, 12.0].iter().enumerate() {
                let x = c.x - 5.5 + i as f32 * 3.7;
                p.rect_filled(Rect::from_min_max(pos2(x - 1.2, c.y + 6.0 - h), pos2(x + 1.2, c.y + 6.0)), 0.8, color);
            }
        }
        Glyph::Inbox => {
            let r = Rect::from_center_size(c, vec2(13.0, 11.0));
            p.rect_stroke(r, 2.0, s, StrokeKind::Middle);
            p.line_segment([pos2(r.left(), c.y + 1.0), pos2(c.x - 2.5, c.y + 1.0)], s);
            p.line_segment([pos2(c.x + 2.5, c.y + 1.0), pos2(r.right(), c.y + 1.0)], s);
            p.line_segment([pos2(c.x - 2.5, c.y + 1.0), pos2(c.x - 1.5, c.y + 3.0)], s);
            p.line_segment([pos2(c.x - 1.5, c.y + 3.0), pos2(c.x + 1.5, c.y + 3.0)], s);
            p.line_segment([pos2(c.x + 1.5, c.y + 3.0), pos2(c.x + 2.5, c.y + 1.0)], s);
        }
        Glyph::Down => {
            p.line_segment([pos2(c.x, c.y - 6.0), pos2(c.x, c.y + 3.0)], s);
            p.line_segment([pos2(c.x - 4.0, c.y - 0.5), pos2(c.x, c.y + 3.5)], s);
            p.line_segment([pos2(c.x + 4.0, c.y - 0.5), pos2(c.x, c.y + 3.5)], s);
            p.line_segment([pos2(c.x - 5.5, c.y + 6.0), pos2(c.x + 5.5, c.y + 6.0)], s);
        }
        Glyph::Up => {
            p.line_segment([pos2(c.x, c.y + 6.0), pos2(c.x, c.y - 5.0)], s);
            p.line_segment([pos2(c.x - 4.0, c.y - 1.5), pos2(c.x, c.y - 5.5)], s);
            p.line_segment([pos2(c.x + 4.0, c.y - 1.5), pos2(c.x, c.y - 5.5)], s);
        }
        Glyph::Clock => {
            p.circle_stroke(c, 6.2, s);
            p.line_segment([c, c + vec2(0.0, -3.8)], s);
            p.line_segment([c, c + vec2(2.8, 1.6)], s);
        }
        Glyph::Check => {
            p.circle_stroke(c, 6.2, s);
            p.line_segment([c + vec2(-3.0, 0.2), c + vec2(-0.8, 2.6)], s);
            p.line_segment([c + vec2(-0.8, 2.6), c + vec2(3.2, -2.4)], s);
        }
        Glyph::Alert => {
            let pts = vec![pos2(c.x, c.y - 6.5), pos2(c.x + 6.8, c.y + 5.5), pos2(c.x - 6.8, c.y + 5.5), pos2(c.x, c.y - 6.5)];
            p.add(egui::Shape::line(pts, s));
            p.line_segment([c + vec2(0.0, -2.2), c + vec2(0.0, 1.6)], Stroke::new(1.6, color));
            p.circle_filled(c + vec2(0.0, 3.6), 1.0, color);
        }
        Glyph::Layers => {
            for dy in [-3.0, 0.5, 4.0] {
                let pts = vec![pos2(c.x - 6.0, c.y + dy), pos2(c.x, c.y + dy - 3.0), pos2(c.x + 6.0, c.y + dy), pos2(c.x, c.y + dy + 3.0), pos2(c.x - 6.0, c.y + dy)];
                p.add(egui::Shape::line(pts, Stroke::new(1.2, color)));
            }
        }
        Glyph::Plus => {
            p.line_segment([c + vec2(-5.0, 0.0), c + vec2(5.0, 0.0)], Stroke::new(1.8, color));
            p.line_segment([c + vec2(0.0, -5.0), c + vec2(0.0, 5.0)], Stroke::new(1.8, color));
        }
        Glyph::Close => {
            p.line_segment([c + vec2(-4.0, -4.0), c + vec2(4.0, 4.0)], s);
            p.line_segment([c + vec2(4.0, -4.0), c + vec2(-4.0, 4.0)], s);
        }
        Glyph::Rows => {
            for dy in [-4.0, 0.0, 4.0] {
                p.line_segment([pos2(c.x - 6.0, c.y + dy), pos2(c.x + 6.0, c.y + dy)], s);
            }
        }
    }
}

/// Circular icon button; `filled` is the primary (accent) style.
pub fn round_button(ui: &mut Ui, rect: Rect, id: Id, g: Glyph, p: &Pal, filled: bool) -> egui::Response {
    let r = ui.interact(rect, id, Sense::click());
    let (fill, fg) = if filled {
        (if r.hovered() { p.button.gamma_multiply(0.85) } else { p.button }, Color32::WHITE)
    } else {
        (if r.hovered() { p.hover } else { Color32::TRANSPARENT }, if r.hovered() { p.text } else { p.sub })
    };
    ui.painter().circle_filled(rect.center(), rect.width() / 2.0, fill);
    if r.has_focus() {
        ui.painter().circle_stroke(rect.center(), rect.width() / 2.0 + 1.0, Stroke::new(1.5, p.accent));
    }
    paint_glyph(ui, rect, g, fg);
    r
}

/// Rounded-square icon button for headers and the toolbar, with a tooltip and a spoken name.
pub fn icon_button(ui: &mut Ui, rect: Rect, id: Id, g: Glyph, p: &Pal, on: bool, label: &str) -> egui::Response {
    let r = ui.interact(rect, id, Sense::click());
    let fill = if on {
        p.accent.gamma_multiply(0.16)
    } else if r.hovered() {
        p.hover
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect_filled(rect, tokens::RADIUS_MD, fill);
    if r.has_focus() {
        ui.painter().rect_stroke(rect, tokens::RADIUS_MD, Stroke::new(1.5, p.accent), StrokeKind::Inside);
    }
    paint_glyph(ui, rect, g, if on { p.accent_text } else if r.hovered() { p.text } else { p.sub });
    a11y(&r, label);
    r.on_hover_text(label)
}

/// Small rounded count, right-aligned at `right_center`.
pub fn count_badge(ui: &Ui, right_center: egui::Pos2, n: usize, bg: Color32, fg: Color32) -> Rect {
    let text = if n > 999 { "999+".to_string() } else { n.to_string() };
    let g = ui.painter().layout_no_wrap(text, FontId::proportional(tokens::TEXT_CAPTION), fg);
    let w = (g.size().x + 10.0).max(18.0);
    let r = Rect::from_min_max(pos2(right_center.x - w, right_center.y - 8.0), pos2(right_center.x, right_center.y + 8.0));
    ui.painter().rect_filled(r, 8.0, bg);
    let gs = g.size();
    ui.painter().galley(r.center() - gs / 2.0, g, fg);
    r
}

pub fn primary_button(text: impl Into<String>, p: &Pal) -> egui::Button<'static> {
    egui::Button::new(RichText::new(text.into()).color(Color32::WHITE).strong()).fill(p.button).min_size(vec2(96.0, 28.0))
}

/// Uppercase section heading used in the sidebar, menus and Insights.
pub fn section_label(ui: &mut Ui, text: &str, p: &Pal) {
    ui.label(RichText::new(text.to_uppercase()).size(tokens::TEXT_CAPTION).strong().color(p.sub));
}

/// A placeholder bar shown while something loads (pulses unless motion is reduced).
pub fn skeleton(ui: &Ui, rect: Rect, p: &Pal, reduce_motion: bool) {
    let a = if reduce_motion {
        0.6
    } else {
        let t = ui.input(|i| i.time) as f32;
        ui.ctx().request_repaint();
        0.45 + 0.25 * (t * 3.0).sin().abs()
    };
    ui.painter().rect_filled(rect, tokens::RADIUS_SM, p.track.gamma_multiply(a + 0.3));
}

/// The new-download button and link field share this shape: rounded left, square right.
pub fn left_round() -> CornerRadius {
    CornerRadius { nw: 4, sw: 4, ne: 0, se: 0 }
}

pub fn right_round() -> CornerRadius {
    CornerRadius { nw: 0, sw: 0, ne: 4, se: 4 }
}


fn ellipse_points(c: egui::Pos2, rx: f32, ry: f32, tilt: f32) -> Vec<egui::Pos2> {
    let (s, co) = tilt.sin_cos();
    (0..20)
        .map(|i| {
            let a = i as f32 / 20.0 * std::f32::consts::TAU;
            let (x, y) = (rx * a.cos(), ry * a.sin());
            pos2(c.x + x * co - y * s, c.y + x * s + y * co)
        })
        .collect()
}

/// How lively the speed cat should be, 0..1. With a limit set it's speed ÷ limit; without one
/// it's a log scale from 16 KB/s (barely moving) to 10 MB/s (flat out).
pub fn cat_pace(speed_bps: f64, limit_bps: u64) -> f32 {
    if speed_bps < 1024.0 {
        return 0.0;
    }
    let f = if limit_bps > 0 {
        speed_bps / limit_bps as f64
    } else {
        (speed_bps / 16_384.0).log10() / (10.0 * 1_048_576.0 / 16_384.0f64).log10()
    };
    f.clamp(0.05, 1.0) as f32
}

/// The speed-limit icon: a cat sitting still while nothing downloads, and running (legs
/// moving with `phase`, faster and stretched out with `pace`) while something does.
/// `rect` is about 30 × 22 points; the cat faces right.
pub fn paint_cat(ui: &Ui, rect: Rect, color: Color32, accent: Color32, pace: f32, phase: f32) {
    let p = ui.painter();
    let c = rect.center();
    let thin = Stroke::new(1.6, color);
    let ear = |tip: egui::Pos2, a: egui::Pos2, b: egui::Pos2| egui::Shape::convex_polygon(vec![a, tip, b], color, Stroke::NONE);
    if pace <= 0.0 {
        // Sitting still: upright body, head on top, tail curled round the front paws.
        let body = pos2(c.x - 2.0, c.y + 3.0);
        p.add(egui::Shape::convex_polygon(ellipse_points(body, 5.0, 6.2, 0.15), color, Stroke::NONE));
        let head = pos2(c.x + 1.5, c.y - 4.6);
        p.circle_filled(head, 3.9, color);
        p.add(ear(head + vec2(-2.9, -5.6), head + vec2(-3.6, -1.2), head + vec2(-0.6, -3.4)));
        p.add(ear(head + vec2(2.6, -5.8), head + vec2(0.4, -3.6), head + vec2(3.7, -1.4)));
        // Eyes: two small accent slits.
        p.line_segment([head + vec2(-1.6, -0.2), head + vec2(-0.6, -0.2)], Stroke::new(1.0, accent));
        p.line_segment([head + vec2(1.0, -0.2), head + vec2(2.0, -0.2)], Stroke::new(1.0, accent));
        let tail: Vec<_> = (0..=12)
            .map(|i| {
                let a = std::f32::consts::PI * (0.15 + i as f32 / 12.0 * 0.95);
                pos2(body.x + 1.0 + 6.5 * a.cos(), body.y + 4.6 + 2.6 * a.sin())
            })
            .collect();
        p.add(egui::Shape::line(tail, Stroke::new(1.8, color)));
        // Ground line, so it reads as "parked".
        p.line_segment([pos2(rect.left() + 3.0, c.y + 9.6), pos2(rect.right() - 3.0, c.y + 9.6)], Stroke::new(1.0, color.gamma_multiply(0.35)));
        return;
    }
    // Running: the body stretches and the stride lengthens as the pace goes up.
    let stretch = 1.0 + 0.25 * pace;
    let bob = (phase * 2.0).sin() * 0.8;
    let body = pos2(c.x - 1.0, c.y + 1.0 + bob);
    p.add(egui::Shape::convex_polygon(ellipse_points(body, 6.8 * stretch, 3.3, -0.06), color, Stroke::NONE));
    let head = pos2(body.x + 7.4 * stretch, body.y - 2.6);
    p.circle_filled(head, 3.3, color);
    p.add(ear(head + vec2(-1.6, -5.2), head + vec2(-2.9, -1.6), head + vec2(0.0, -2.9)));
    p.add(ear(head + vec2(1.6, -5.2), head + vec2(0.2, -3.0), head + vec2(3.0, -1.4)));
    p.circle_filled(head + vec2(1.3, -0.4), 0.9, accent);
    // Tail streams back, flatter when faster.
    let tail_end = pos2(body.x - 6.8 * stretch - 4.5, body.y - 4.5 + 3.0 * pace + (phase).sin() * 0.8);
    p.add(egui::Shape::line(
        vec![pos2(body.x - 5.8 * stretch, body.y - 0.8), pos2(body.x - 8.0 * stretch, body.y - 2.6 + pace), tail_end],
        Stroke::new(1.8, color),
    ));
    // Legs: a gallop, front and back pairs half a stride apart.
    let reach = 0.45 + 0.55 * pace;
    let leg = |hip: egui::Pos2, swing: f32| {
        let a = std::f32::consts::FRAC_PI_2 + swing * reach;
        let len = 4.6;
        p.line_segment([hip, pos2(hip.x + len * a.cos() * 1.1, hip.y + len * a.sin())], thin);
    };
    let front = pos2(body.x + 4.0 * stretch, body.y + 2.0);
    let back = pos2(body.x - 4.4 * stretch, body.y + 2.0);
    leg(front, -(phase).sin());
    leg(front + vec2(-1.2, 0.0), -(phase + 0.6).sin());
    leg(back, (phase).sin());
    leg(back + vec2(1.2, 0.0), (phase + 0.6).sin());
    // Speed lines when going fast.
    if pace > 0.45 {
        let n = if pace > 0.8 { 3 } else { 2 };
        for i in 0..n {
            let y = body.y + 0.5 + i as f32 * 2.4;
            let x0 = rect.left() - 4.0 + (i % 2) as f32 * 1.5;
            p.line_segment([pos2(x0, y), pos2(x0 + 3.0 + 2.0 * pace, y)], Stroke::new(1.1, accent.gamma_multiply(0.8)));
        }
    }
}

#[cfg(test)]
mod cat_tests {
    #[test]
    fn pace_follows_speed() {
        assert_eq!(super::cat_pace(0.0, 0), 0.0);
        assert!(super::cat_pace(50_000.0, 0) < super::cat_pace(5_000_000.0, 0));
        assert_eq!(super::cat_pace(50_000_000.0, 0), 1.0);
        // With a limit, running at the limit is full pace.
        assert_eq!(super::cat_pace(100_000.0, 100_000), 1.0);
        assert!((super::cat_pace(50_000.0, 100_000) - 0.5).abs() < 1e-6);
    }
}

#[cfg(test)]
mod contrast_tests {
    use super::*;
    fn lum(c: Color32) -> f64 {
        let f = |v: u8| {
            let x = v as f64 / 255.0;
            if x <= 0.03928 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * f(c.r()) + 0.7152 * f(c.g()) + 0.0722 * f(c.b())
    }
    fn ratio(a: Color32, b: Color32) -> f64 {
        let (x, y) = (lum(a).max(lum(b)), lum(a).min(lum(b)));
        (x + 0.05) / (y + 0.05)
    }
    #[test]
    fn palette_text_reaches_4_5_to_1() {
        for dark in [false, true] {
            let p = pal(dark);
            let texts = [("text", p.text), ("sub", p.sub), ("faint", p.faint), ("accent_text", p.accent_text), ("success", p.success), ("warning", p.warning), ("danger", p.danger), ("violet", p.violet)];
            for (n, t) in texts {
                for (s, surface) in [("bg", p.bg), ("sidebar", p.sidebar), ("card", p.card)] {
                    let r = ratio(t, surface);
                    assert!(r >= 4.5, "{n} on {s} (dark {dark}) is {r:.2}");
                }
            }
            assert!(ratio(Color32::WHITE, p.button) >= 4.5, "button dark {dark} {:.2}", ratio(Color32::WHITE, p.button));
        }
        for k in crate::grab::Kind::ALL {
            assert!(ratio(Color32::WHITE, k.color()) >= 4.5, "{:?}", k);
        }
    }
}
