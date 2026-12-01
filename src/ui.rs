//! App shell: title-bar toolbar, sidebar, central view, status bar, keyboard shortcuts.

pub use crate::design::*;

use crate::app::*;
use crate::features::{ToastKind, View};
use crate::model::*;
use egui::{pos2, vec2, Align2, Color32, FontId, Frame, Id, Key, Margin, Rect, Sense, Stroke, StrokeKind, Ui};

impl App {
    pub fn is_dark(&self, ctx: &egui::Context) -> bool {
        match self.st.settings.appearance() {
            Appearance::Light => false,
            Appearance::Dark => true,
            Appearance::System => ctx.system_theme() == Some(egui::Theme::Dark),
        }
    }

    /// Re-style only when the look changes (appearance, the system's theme, the motion setting).
    pub fn refresh_style(&mut self, ctx: &egui::Context) {
        let key = (self.is_dark(ctx), self.st.settings.reduce_motion);
        if self.style_key != Some(key) {
            apply_style(ctx, key.0, key.1);
            self.style_key = Some(key);
        }
    }

    pub fn row_height(&self) -> f32 {
        if self.st.settings.compact {
            tokens::ROW_H_COMPACT
        } else {
            tokens::ROW_H
        }
    }

    pub fn sidebar_visible(&self, width: f32) -> bool {
        self.st.settings.sidebar_open && width >= 620.0
    }

    pub fn draw(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let p = pal(self.is_dark(&ctx));
        egui::Panel::top("toolbar")
            .exact_size(tokens::TOOLBAR_H)
            .resizable(false)
            .show_separator_line(false)
            .frame(Frame::new().fill(p.bar))
            .show(ui, |ui| self.toolbar(ui, &p));
        egui::Panel::bottom("statusbar")
            .exact_size(tokens::STATUS_H)
            .resizable(false)
            .show_separator_line(false)
            .frame(Frame::new().fill(p.bg))
            .show(ui, |ui| self.status_bar(ui, &p));
        if self.sidebar_visible(ctx.content_rect().width()) {
            egui::Panel::left("sidebar")
                .exact_size(tokens::SIDEBAR_W)
                .resizable(false)
                .show_separator_line(false)
                .frame(Frame::new().fill(p.sidebar).inner_margin(Margin { left: 10, right: 10, top: 10, bottom: 8 }))
                .show(ui, |ui| self.sidebar(ui, &p));
        }
        egui::CentralPanel::no_frame()
            .frame(Frame::new().fill(p.bg).inner_margin(Margin { left: 17, right: 17, top: 0, bottom: 4 }))
            .show(ui, |ui| match self.view {
                View::List => self.task_list(ui, &p),
                View::Insights => self.insights_view(ui, &p),
            });

        self.windows(&ctx, &p);
        self.activity_popover(&ctx, &p);
        self.palette_window(&ctx, &p);
        self.shortcuts(&ctx);
    }

    fn shortcuts(&mut self, ctx: &egui::Context) {
        struct Keys {
            new_task: bool,
            del: bool,
            prefs: bool,
            all: bool,
            space: bool,
            info: bool,
            esc: bool,
            palette: bool,
            find: bool,
            side: bool,
            down: bool,
            up: bool,
            go_list: bool,
            go_insights: bool,
            grab: bool,
            undo: bool,
            open: bool,
        }
        let k = ctx.input(|i| {
            let cmd = i.modifiers.command;
            Keys {
                new_task: cmd && i.key_pressed(Key::N),
                del: i.key_pressed(Key::Delete) || i.key_pressed(Key::Backspace),
                prefs: cmd && i.key_pressed(Key::Comma),
                all: cmd && i.key_pressed(Key::A),
                space: i.key_pressed(Key::Space),
                info: cmd && i.key_pressed(Key::I),
                esc: i.key_pressed(Key::Escape),
                palette: cmd && i.key_pressed(Key::K),
                find: cmd && i.key_pressed(Key::F),
                side: cmd && i.key_pressed(Key::Backslash),
                down: i.key_pressed(Key::ArrowDown),
                up: i.key_pressed(Key::ArrowUp),
                go_list: cmd && i.key_pressed(Key::Num1),
                go_insights: cmd && i.key_pressed(Key::Num2),
                grab: cmd && i.modifiers.shift && i.key_pressed(Key::G),
                undo: cmd && i.key_pressed(Key::Z),
                open: cmd && i.key_pressed(Key::O),
            }
        });
        if k.palette {
            self.palette = if self.palette.is_some() { None } else { Some(crate::palette::PaletteState::default()) };
        }
        let modal_open = self.form.is_some() || self.confirm_delete.is_some() || self.palette.is_some() || self.grab.is_some() || self.add_torrent.is_some() || self.extras.create.is_some();
        let free = !modal_open && !ctx.egui_wants_keyboard_input();
        if !modal_open {
            if k.find {
                self.view = View::List;
                self.focus_search = true;
            }
            if k.side {
                self.st.settings.sidebar_open = !self.st.settings.sidebar_open;
                self.mark_dirty();
            }
            if k.go_list {
                self.view = View::List;
            }
            if k.go_insights {
                self.view = View::Insights;
            }
            if k.open {
                self.pick_torrent_file();
            }
            if k.grab {
                self.open_grab("");
            }
        }
        if k.undo && free && self.undo_buf.is_some() {
            self.undo_remove();
        }
        if free && self.view == View::List {
            let chosen: Vec<u64> = self.st.tasks.iter().filter(|t| self.picked.contains(&t.id)).map(|t| t.id).collect();
            if k.all {
                self.picked = self.visible_ids().into_iter().collect();
            }
            if k.esc {
                self.picked.clear();
                self.show_activity = false;
            }
            if k.down || k.up {
                // Arrow keys move the selection through the visible list.
                let order = self.visible_ids();
                if !order.is_empty() {
                    let cur = self.selected.and_then(|s| order.iter().position(|x| *x == s));
                    let next = match (cur, k.down) {
                        (None, true) => 0,
                        (None, false) => order.len() - 1,
                        (Some(i), true) => (i + 1).min(order.len() - 1),
                        (Some(i), false) => i.saturating_sub(1),
                    };
                    self.selected = Some(order[next]);
                    self.picked.clear();
                    self.picked.insert(order[next]);
                    self.kbd_scroll = true;
                }
            }
            if k.space && !chosen.is_empty() {
                // Space starts the chosen downloads, or stops them when any is running.
                let running = chosen.iter().any(|id| matches!(self.task(*id).map(|t| t.status), Some(Status::Active | Status::Queued | Status::Seeding)));
                for id in &chosen {
                    if running {
                        self.stop_task(*id);
                    } else {
                        self.start_task(*id);
                    }
                }
            }
            if k.info {
                if let Some(id) = chosen.first().copied().or(self.selected) {
                    self.info_task = Some(id);
                }
            }
            if k.del && !chosen.is_empty() {
                self.remove_with_undo(&chosen);
            }
        }
        if k.new_task && self.form.is_none() {
            self.form = Some(self.blank_form(String::new()));
        }
        if k.prefs {
            self.show_prefs = true;
        }
        // ⌘V anywhere (when no text box has the cursor) adds the links on the clipboard.
        let typing = ctx.egui_wants_keyboard_input();
        let pasted: Option<String> = ctx.input(|i| {
            i.events.iter().find_map(|e| match e {
                egui::Event::Paste(t) => Some(t.clone()),
                _ => None,
            })
        });
        if let Some(t) = pasted {
            if !typing && !modal_open {
                self.add_links_from_text(&t);
            }
        }
        // Text files (or web pages saved from a browser) dropped on the window: take their links.
        let dropped: Vec<std::path::PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).collect());
        if !dropped.is_empty() {
            let mut text = String::new();
            let mut too_big = 0;
            for path in dropped {
                let small = std::fs::metadata(&path).map(|m| m.len() < 8_000_000).unwrap_or(false);
                if path.extension().map(|e| e.eq_ignore_ascii_case("torrent")).unwrap_or(false) {
                    self.open_torrent_file(&path);
                    continue;
                }
                if !small {
                    too_big += 1;
                    continue;
                }
                if let Ok(bytes) = std::fs::read(&path) {
                    text.push_str(&String::from_utf8_lossy(&bytes));
                    text.push('\n');
                }
            }
            if too_big > 0 {
                self.toast(ToastKind::Warning, "Files over 8 MB were skipped; drop text files or saved web pages.");
            }
            if !text.trim().is_empty() {
                self.add_links_from_text(&text);
            }
        }
    }

    fn toolbar(&mut self, ui: &mut Ui, p: &Pal) {
        let rect = ui.max_rect();
        let bg = ui.interact(rect, Id::NULL.with("bar_bg"), Sense::click_and_drag());
        if bg.drag_started() {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }
        if bg.double_clicked() {
            let max = ui.ctx().input(|i| i.viewport().maximized.unwrap_or(false));
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Maximized(!max));
        }
        ui.painter().line_segment(
            [pos2(rect.left(), rect.bottom() - 0.5), pos2(rect.right(), rect.bottom() - 0.5)],
            Stroke::new(1.0, p.bar_line),
        );
        let y = rect.center().y;
        let cx = rect.center().x;
        let half = (rect.width() / 2.0 - 120.0).clamp(140.0, 203.0);
        let plus = Rect::from_min_size(pos2(cx - half, rect.top() + 6.0), vec2(30.0, 24.0));

        // Left: sidebar toggle, then the cat and the name when there's room.
        let toggle = Rect::from_center_size(pos2(rect.left() + 90.0, y), vec2(26.0, 24.0));
        let mut brand_left = rect.left() + 78.0;
        if toggle.right() < plus.left() - 8.0 {
            let open = self.sidebar_visible(ui.ctx().content_rect().width());
            let label = if open { "Hide sidebar (⌘\\)" } else { "Show sidebar (⌘\\)" };
            if icon_button(ui, toggle, Id::NULL.with("side_toggle"), Glyph::Sidebar, p, false, label).clicked() {
                self.st.settings.sidebar_open = !open;
                self.mark_dirty();
            }
            brand_left = toggle.right() + 10.0;
        }
        if let Some(logo) = &self.logo {
            let room = plus.left() - brand_left;
            if room > 34.0 {
                let r = Rect::from_min_size(pos2(brand_left, y - 11.0), vec2(22.0, 22.0));
                ui.painter().image(logo.id(), r, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
                if room > 104.0 {
                    ui.painter().text(pos2(r.right() + 6.0, y), Align2::LEFT_CENTER, "CatFetcher", FontId::proportional(tokens::TEXT_LABEL), p.text);
                }
            }
        }

        // Centre: the add button and link field, one control as in the original.
        let field = Rect::from_min_max(pos2(plus.right(), plus.top()), pos2(cx + half, plus.bottom()));
        let pr = ui.interact(plus, Id::NULL.with("plus"), Sense::click()).on_hover_text("New download (⌘N)");
        a11y(&pr, "New download");
        ui.painter().rect_filled(plus, left_round(), if pr.hovered() { p.button.gamma_multiply(0.9) } else { p.button });
        paint_glyph(ui, plus, Glyph::Plus, Color32::WHITE);
        if pr.clicked() {
            let links = extract_links(&self.url_input).join("\n");
            self.url_input.clear();
            self.form = Some(self.blank_form(links));
        }
        ui.painter().rect(field, right_round(), p.field, Stroke::new(1.0, p.field_border), StrokeKind::Inside);
        let n_links = extract_links(&self.url_input).len();
        let has_text = !self.url_input.trim().is_empty();
        let btn_label = if !has_text {
            "Paste".to_string()
        } else if n_links > 1 {
            format!("Download {}", n_links)
        } else {
            "Download".to_string()
        };
        let bg_btn = ui.painter().layout_no_wrap(btn_label.clone(), FontId::proportional(tokens::TEXT_SMALL), if has_text { Color32::WHITE } else { p.accent_text });
        let bw = bg_btn.size().x + 16.0;
        let brect = Rect::from_min_max(pos2(field.right() - bw - 3.0, field.top() + 3.0), pos2(field.right() - 3.0, field.bottom() - 3.0));
        let br = ui.interact(brect, Id::NULL.with("field_btn"), Sense::click());
        a11y(&br, &btn_label);
        let (bfill, bstroke) = if has_text {
            (if br.hovered() { p.button.gamma_multiply(0.88) } else { p.button }, Stroke::NONE)
        } else {
            (if br.hovered() { p.accent.gamma_multiply(0.12) } else { Color32::TRANSPARENT }, Stroke::new(1.0, p.accent.gamma_multiply(0.5)))
        };
        ui.painter().rect(brect, 3.0, bfill, bstroke, StrokeKind::Inside);
        let bgh = bg_btn.size();
        ui.painter().galley(brect.center() - bgh / 2.0, bg_btn, p.accent);
        let br = br.on_hover_text(if has_text { "Add these links to the download list" } else { "Add every link on the clipboard (one or many)" });
        let te = egui::TextEdit::singleline(&mut self.url_input)
            .hint_text("Paste links or magnet links here")
            .frame(Frame::NONE)
            .font(FontId::proportional(14.5))
            .align(Align2::LEFT_CENTER);
        let text_rect = Rect::from_min_max(pos2(field.left() + 8.0, field.top()), pos2(brect.left() - 4.0, field.bottom() - 5.0));
        let r = ui.put(text_rect, te).on_hover_text("Paste a link, or many at once, then press Return. A web page address lists the files on that page.");
        if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
            self.submit_url_bar();
        }
        if br.clicked() {
            if has_text {
                self.submit_url_bar();
            } else {
                self.paste_from_clipboard();
            }
        }

        // Right: Grab Links, search & commands, activity, more.
        let menu_rect = Rect::from_center_size(pos2(rect.right() - 22.0, y), vec2(26.0, 24.0));
        let bell_rect = menu_rect.translate(vec2(-30.0, 0.0));
        let cmd_rect = bell_rect.translate(vec2(-30.0, 0.0));
        let pill = Rect::from_min_max(pos2(cmd_rect.left() - 98.0, y - 12.0), pos2(cmd_rect.left() - 8.0, y + 12.0));
        let grab_clicked = if pill.left() > field.right() + 10.0 {
            let r = ui.interact(pill, Id::NULL.with("grab_btn"), Sense::click()).on_hover_text("List the files a web page links to and pick which to download (⇧⌘G)");
            a11y(&r, "Grab links from a web page");
            let fill = if r.hovered() { p.accent.gamma_multiply(0.14) } else { p.card.gamma_multiply(0.7) };
            ui.painter().rect(pill, 12.0, fill, Stroke::new(1.0, p.accent.gamma_multiply(0.45)), StrokeKind::Inside);
            paint_glyph(ui, Rect::from_center_size(pos2(pill.left() + 15.0, y), vec2(20.0, 20.0)), Glyph::Globe, p.accent_text);
            ui.painter().text(pos2(pill.left() + 28.0, y), Align2::LEFT_CENTER, "Grab Links", FontId::proportional(12.5), p.accent_text);
            r.clicked()
        } else if cmd_rect.left() - 30.0 > field.right() + 4.0 {
            icon_button(ui, cmd_rect.translate(vec2(-30.0, 0.0)), Id::NULL.with("grab_btn"), Glyph::Globe, p, false, "Grab links from a web page").clicked()
        } else {
            false
        };
        if grab_clicked {
            let page = extract_links(&self.url_input).into_iter().next().unwrap_or_default();
            if !page.is_empty() {
                self.url_input.clear();
            }
            self.open_grab(&page);
        }
        if icon_button(ui, cmd_rect, Id::NULL.with("cmd_btn"), Glyph::Search, p, self.palette.is_some(), "Search and commands (⌘K)").clicked() {
            self.palette = if self.palette.is_some() { None } else { Some(crate::palette::PaletteState::default()) };
        }
        let bell = icon_button(ui, bell_rect, Id::NULL.with("bell_btn"), Glyph::Bell, p, self.show_activity, "Recent activity");
        if self.unread > 0 {
            count_badge(ui, pos2(bell_rect.right() + 3.0, bell_rect.top() + 3.0), self.unread, p.danger, Color32::WHITE);
        }
        if bell.clicked() {
            self.show_activity = !self.show_activity;
            self.unread = 0;
        }
        let mr = icon_button(ui, menu_rect, Id::NULL.with("menu_btn"), Glyph::Menu, p, false, "More");
        egui::Popup::menu(&mr).width(250.0).show(|ui| self.main_menu(ui));
    }

    fn main_menu(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let item = |ui: &mut Ui, label: &str, keys: &str| -> bool { ui.add(egui::Button::new(label).shortcut_text(keys)).clicked() };
        if item(ui, "New Download…", "⌘N") {
            self.form = Some(self.blank_form(String::new()));
            ui.close();
        }
        if item(ui, "Open Torrent File…", "⌘O") {
            ui.close();
            self.pick_torrent_file();
        }
        ui.menu_button("Create Torrent From", |ui| {
            if ui.button("File…").clicked() {
                ui.close();
                self.open_create_torrent(false);
            }
            if ui.button("Folder…").clicked() {
                ui.close();
                self.open_create_torrent(true);
            }
        });
        if item(ui, "Grab Links from a Web Page…", "⇧⌘G") {
            self.open_grab("");
            ui.close();
        }
        if item(ui, "Add Links from Clipboard", "⌘V") {
            self.paste_from_clipboard();
            ui.close();
        }
        if item(ui, "Import Links from a File…", "") {
            ui.close();
            self.import_links_file();
        }
        if item(ui, "Export Links to Downloads", "") {
            self.run_cmd(&ctx, crate::palette::Cmd::ExportLinks);
            ui.close();
        }
        ui.separator();
        if item(ui, "Resume All", "") {
            self.start_all();
            ui.close();
        }
        if item(ui, "Pause All", "") {
            self.stop_all();
            ui.close();
        }
        if item(ui, "Try Failed Downloads Again", "") {
            self.retry_failed();
            ui.close();
        }
        if item(ui, "Clear Finished Downloads", "") {
            self.run_cmd(&ctx, crate::palette::Cmd::RemoveFinished);
            ui.close();
        }
        ui.separator();
        if item(ui, "Search and Commands…", "⌘K") {
            self.palette = Some(crate::palette::PaletteState::default());
            ui.close();
        }
        if item(ui, "Insights", "⌘2") {
            self.view = View::Insights;
            ui.close();
        }
        if item(ui, "Message Log", "") {
            self.show_log = true;
            ui.close();
        }
        if item(ui, "Bandwidth Activity", "") {
            self.show_bandwidth = true;
            ui.close();
        }
        ui.separator();
        if item(ui, "Preferences…", "⌘,") {
            self.show_prefs = true;
            ui.close();
        }
        if item(ui, "Quit", "⌘Q") {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            ui.close();
        }
    }
}
