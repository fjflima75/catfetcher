//! The downloads list: header (breadcrumb, filter/sort menu, list search, list actions),
//! the cards, empty states, first-run guidance and the bottom status bar.

use crate::app::*;
use crate::features::ToastKind;
use crate::model::*;
use crate::ui::*;
use egui::{pos2, vec2, Align2, Color32, FontId, Frame, Id, Key, Rect, RichText, Sense, Stroke, StrokeKind, Ui};

impl App {
    pub fn visible_ids(&self) -> Vec<u64> {
        let q = self.search.trim().to_lowercase();
        let mut v: Vec<&Task> = self
            .st
            .tasks
            .iter()
            .filter(|t| self.filter.matches(t.status))
            .filter(|t| !self.only_fav || t.favorite)
            .filter(|t| self.tag_filter.as_ref().map(|tag| t.tags.contains(tag)).unwrap_or(true))
            .filter(|t| {
                q.is_empty()
                    || t.display_name().to_lowercase().contains(&q)
                    || t.url.to_lowercase().contains(&q)
                    || t.description.to_lowercase().contains(&q)
                    || t.extension() == q.trim_start_matches('.')
            })
            .collect();
        match self.sort {
            Sort::Priority => {}
            Sort::Name => v.sort_by_key(|t| t.display_name().to_lowercase()),
            Sort::Size => v.sort_by_key(|t| std::cmp::Reverse(t.total)),
            Sort::Date => v.sort_by_key(|t| std::cmp::Reverse(t.created)),
        }
        v.into_iter().map(|t| t.id).collect()
    }

    /// Where you are: "Downloads › Finished › #music › “zip”".
    pub fn breadcrumb_parts(&self) -> Vec<String> {
        let mut parts = vec!["Downloads".to_string()];
        if self.only_fav {
            parts.push("Favourites".into());
            if self.filter != Filter::All {
                parts.push(self.filter.label().to_string());
            }
        } else {
            parts.push(self.filter.label().to_string());
        }
        if let Some(t) = &self.tag_filter {
            parts.push(format!("#{}", t));
        }
        if !self.search.trim().is_empty() {
            parts.push(format!("“{}”", self.search.trim()));
        }
        parts
    }

    pub fn clear_filters(&mut self) {
        self.filter = Filter::All;
        self.only_fav = false;
        self.tag_filter = None;
        self.search.clear();
    }

    pub fn task_list(&mut self, ui: &mut Ui, p: &Pal) {
        let (hrect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 36.0), Sense::hover());
        let cy = hrect.center().y + 0.5;
        let narrow = hrect.width() < 470.0;
        let x_end = self.breadcrumb(ui, hrect, cy, narrow, p);

        // Right side: list actions, then the list filter box.
        let b = Rect::from_center_size(pos2(hrect.right() - 13.0, cy), vec2(26.0, 24.0));
        if icon_button(ui, b, Id::NULL.with("pause_all"), Glyph::Pause, p, false, "Pause all").clicked() {
            self.stop_all();
        }
        let b2 = b.translate(vec2(-28.0, 0.0));
        if icon_button(ui, b2, Id::NULL.with("resume_all"), Glyph::Play, p, false, "Resume all").clicked() {
            self.start_all();
        }
        let b3 = b2.translate(vec2(-28.0, 0.0));
        let dens = if self.st.settings.compact { "Comfortable rows" } else { "Compact rows" };
        if icon_button(ui, b3, Id::NULL.with("density"), Glyph::Rows, p, self.st.settings.compact, dens).clicked() {
            self.st.settings.compact = !self.st.settings.compact;
            self.mark_dirty();
        }
        let rx = b3.left() - 8.0;
        let search_w = if narrow { 0.0 } else { (hrect.width() * 0.3).clamp(120.0, 220.0) };
        if search_w > 0.0 && rx - search_w > x_end + 8.0 {
            self.list_search(ui, Rect::from_min_max(pos2(rx - search_w, cy - 12.0), pos2(rx, cy + 12.0)), p);
        } else if self.focus_search {
            // No room for the box: the command palette searches instead.
            self.focus_search = false;
            self.palette = Some(crate::palette::PaletteState::default());
        }

        let ids = self.visible_ids();
        if ids.is_empty() {
            if self.st.tasks.is_empty() {
                self.paste_panel(ui, p);
            } else {
                self.empty_filtered(ui, p);
            }
            return;
        }
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = if self.st.settings.compact { 4.0 } else { 6.0 };
            for id in ids {
                self.task_card(ui, id, p);
            }
            ui.add_space(tokens::SPACE_2);
        });
    }

    /// Draws the breadcrumb; returns where it ends. The last part opens the filter & sort menu
    /// (the original's "All ⌄").
    fn breadcrumb(&mut self, ui: &mut Ui, hrect: Rect, cy: f32, narrow: bool, p: &Pal) -> f32 {
        let parts = self.breadcrumb_parts();
        let last = parts.len() - 1;
        let mut x = hrect.left() + 2.0;
        let mut menu_resp = None;
        let mut go_root = false;
        for (i, part) in parts.iter().enumerate() {
            if narrow && i < last {
                continue;
            }
            let is_last = i == last;
            let col = if is_last { p.text } else { p.sub };
            let g = ui.painter().layout_no_wrap(part.clone(), FontId::proportional(if is_last { 15.5 } else { 14.0 }), col);
            let gs = g.size();
            let r = Rect::from_min_size(pos2(x - 4.0, cy - 12.0), vec2(gs.x + if is_last { 24.0 } else { 8.0 }, 24.0));
            let resp = ui.interact(r, Id::NULL.with(("crumb", i)), Sense::click());
            if resp.hovered() {
                ui.painter().rect_filled(r, tokens::RADIUS_SM, p.hover);
            }
            ui.painter().galley(pos2(x, cy - gs.y / 2.0), g, col);
            if is_last {
                let chev = pos2(x + gs.x + 9.0, cy);
                let cs = Stroke::new(1.5, p.text);
                ui.painter().line_segment([chev + vec2(-3.5, -2.0), chev + vec2(0.0, 1.5)], cs);
                ui.painter().line_segment([chev + vec2(0.0, 1.5), chev + vec2(3.5, -2.0)], cs);
                a11y(&resp, "Filter and sort");
                menu_resp = Some(resp.on_hover_text("Filter and sort"));
                x += gs.x + 26.0;
            } else {
                a11y(&resp, part);
                if resp.on_hover_text("Back to this level").clicked() {
                    go_root = i == 0;
                    if !go_root {
                        self.tag_filter = None;
                        self.search.clear();
                    }
                }
                x += gs.x + 6.0;
                ui.painter().text(pos2(x + 2.0, cy), Align2::LEFT_CENTER, "›", FontId::proportional(14.0), p.faint);
                x += 12.0;
            }
        }
        if go_root {
            self.clear_filters();
        }
        if let Some(hr) = menu_resp {
            egui::Popup::menu(&hr).width(230.0).show(|ui| {
                section_label(ui, "Show", p);
                for f in Filter::ALL {
                    let n = self.st.tasks.iter().filter(|t| f.matches(t.status)).count();
                    if ui.add(egui::Button::selectable(self.filter == f, f.label()).shortcut_text(n.to_string())).clicked() {
                        self.filter = f;
                        ui.close();
                    }
                }
                ui.checkbox(&mut self.only_fav, "Favourites only");
                ui.separator();
                section_label(ui, "Sort by", p);
                for (s, l) in [(Sort::Priority, "Queue order"), (Sort::Name, "Name"), (Sort::Size, "Size"), (Sort::Date, "Date added")] {
                    if ui.add(egui::Button::selectable(self.sort == s, l)).clicked() {
                        self.sort = s;
                        ui.close();
                    }
                }
                if self.view_is_custom() {
                    ui.separator();
                    if ui.button("Save as a view…").clicked() {
                        self.naming_view = Some(String::new());
                        self.st.settings.sidebar_open = true;
                        ui.close();
                    }
                    if ui.button("Clear filters").clicked() {
                        self.clear_filters();
                        ui.close();
                    }
                }
            });
        }
        x
    }

    fn list_search(&mut self, ui: &mut Ui, sr: Rect, p: &Pal) {
        let id = Id::NULL.with("list_search");
        let focused = ui.memory(|m| m.has_focus(id));
        let cy = sr.center().y;
        ui.painter().rect(
            sr,
            tokens::RADIUS_MD,
            p.field,
            Stroke::new(if focused { 1.5 } else { 1.0 }, if focused { p.accent } else { p.border }),
            StrokeKind::Inside,
        );
        paint_glyph(ui, Rect::from_center_size(pos2(sr.left() + 13.0, cy), vec2(16.0, 16.0)), Glyph::Search, p.faint);
        let clear_w = if self.search.is_empty() { 0.0 } else { 20.0 };
        let te = egui::TextEdit::singleline(&mut self.search)
            .id(id)
            .hint_text("Filter list   ⌘F")
            .frame(Frame::NONE)
            .font(FontId::proportional(tokens::TEXT_BODY))
            .align(Align2::LEFT_CENTER);
        let r = ui.put(Rect::from_min_max(pos2(sr.left() + 26.0, sr.top()), pos2(sr.right() - 6.0 - clear_w, sr.bottom() - 3.0)), te);
        if self.focus_search {
            r.request_focus();
            self.focus_search = false;
        }
        if r.has_focus() && ui.input(|i| i.key_pressed(Key::Escape)) {
            self.search.clear();
            r.surrender_focus();
        }
        if clear_w > 0.0 {
            let cr = Rect::from_center_size(pos2(sr.right() - 14.0, cy), vec2(18.0, 18.0));
            if icon_button(ui, cr, Id::NULL.with("clear_search"), Glyph::Close, p, false, "Clear filter").clicked() {
                self.search.clear();
            }
        }
    }

    fn empty_filtered(&mut self, ui: &mut Ui, p: &Pal) {
        let r = ui.available_rect_before_wrap();
        let c = pos2(r.center().x, r.top() + r.height() * 0.3);
        ui.painter().circle_filled(c, 24.0, p.hover);
        paint_glyph(ui, Rect::from_center_size(c, vec2(24.0, 24.0)), Glyph::Inbox, p.sub);
        ui.painter().text(c + vec2(0.0, 42.0), Align2::CENTER_CENTER, "Nothing here", FontId::proportional(tokens::TEXT_TITLE), p.text);
        let why = if !self.search.trim().is_empty() {
            format!("No downloads match “{}”.", self.search.trim())
        } else if self.only_fav {
            "Star a download to keep it in Favourites.".to_string()
        } else {
            format!("No downloads are {} right now.", self.filter.label().to_lowercase())
        };
        ui.painter().text(c + vec2(0.0, 64.0), Align2::CENTER_CENTER, why, FontId::proportional(tokens::TEXT_BODY), p.sub);
        let br = Rect::from_center_size(c + vec2(0.0, 100.0), vec2(170.0, 28.0));
        if ui.put(br, egui::Button::new("Show all downloads")).clicked() {
            self.clear_filters();
        }
    }

    /// Shown while the list is empty: a box to paste one or many links into, plus first steps.
    fn paste_panel(&mut self, ui: &mut Ui, p: &Pal) {
        let avail = ui.available_rect_before_wrap();
        let w = (avail.width() - 24.0).min(540.0);
        let panel = Rect::from_min_size(pos2(avail.center().x - w / 2.0, avail.top() + 14.0), vec2(w, 236.0));
        ui.painter().rect_filled(panel.translate(vec2(0.0, 1.0)), tokens::RADIUS_LG, Color32::from_black_alpha(8));
        ui.painter().rect(panel, tokens::RADIUS_LG, p.card, Stroke::new(1.0, p.border), StrokeKind::Inside);
        let inner = panel.shrink(tokens::SPACE_4);
        let title = if self.st.settings.onboarded { "Add downloads" } else { "Welcome to CatFetcher" };
        ui.painter().text(pos2(inner.left(), inner.top() + 8.0), Align2::LEFT_CENTER, title, FontId::proportional(tokens::TEXT_H2 - 1.0), p.text);
        ui.painter().text(
            pos2(inner.left(), inner.top() + 30.0),
            Align2::LEFT_CENTER,
            "Paste one link or many — one per line, or straight from a web page.",
            FontId::proportional(tokens::TEXT_SMALL),
            p.sub,
        );
        let box_rect = Rect::from_min_max(pos2(inner.left(), inner.top() + 46.0), pos2(inner.right(), inner.bottom() - 40.0));
        ui.painter().rect(box_rect, tokens::RADIUS_MD, p.bg, Stroke::new(1.0, p.field_border), StrokeKind::Inside);
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(box_rect.shrink(6.0)));
        egui::ScrollArea::vertical().id_salt("bulk_scroll").show(&mut child, |ui| {
            ui.add(
                egui::TextEdit::multiline(&mut self.bulk_input)
                    .frame(Frame::NONE)
                    .hint_text("https://example.com/file.zip\nhttps://example.com/video.mp4\n…")
                    .desired_width(f32::INFINITY)
                    .desired_rows(5)
                    .font(FontId::proportional(tokens::TEXT_BODY)),
            );
        });
        let n = extract_links(&self.bulk_input).len();
        let row_y = inner.bottom() - 15.0;
        let (count, col) = if self.bulk_input.trim().is_empty() {
            ("Tip: ⌘V anywhere also works".to_string(), p.sub)
        } else if n == 0 {
            ("No links yet — links start with http://, https:// or magnet:".to_string(), p.warning)
        } else {
            (format!("✓ {} link{} found", n, if n == 1 { "" } else { "s" }), p.success)
        };
        ui.painter().text(pos2(inner.left(), row_y), Align2::LEFT_CENTER, count, FontId::proportional(tokens::TEXT_SMALL), col);
        let add_rect = Rect::from_min_max(pos2(inner.right() - 130.0, row_y - 14.0), pos2(inner.right(), row_y + 14.0));
        let paste_rect = Rect::from_min_max(pos2(add_rect.left() - 166.0, add_rect.top()), pos2(add_rect.left() - 8.0, add_rect.bottom()));
        let add_label = if n > 1 { format!("Download {}", n) } else { "Download".to_string() };
        if ui.put(paste_rect, egui::Button::new("Paste from Clipboard")).clicked() {
            if let Some(t) = clipboard_text() {
                if !self.bulk_input.trim().is_empty() && !self.bulk_input.ends_with('\n') {
                    self.bulk_input.push('\n');
                }
                self.bulk_input.push_str(&t);
            } else {
                self.toast(ToastKind::Warning, "The clipboard is empty. Copy a link first.");
            }
        }
        let add = ui.put(add_rect, primary_button(add_label, p));
        if add.clicked() {
            if n > 0 {
                let text = std::mem::take(&mut self.bulk_input);
                self.add_links_from_text(&text);
            } else {
                self.toast(ToastKind::Warning, "Paste at least one link first.");
            }
        }

        // First-time guidance: three ways in. Afterwards, a single link.
        let steps_top = panel.bottom() + tokens::SPACE_4;
        if !self.st.settings.onboarded && avail.height() > 330.0 {
            let steps: [(Glyph, &str, &str); 3] = [
                (Glyph::Down, "Paste links", "Anywhere with ⌘V"),
                (Glyph::Globe, "Grab from a page", "Pick files by type"),
                (Glyph::Search, "Press ⌘K", "Every action, fast"),
            ];
            let sw = (w - 2.0 * tokens::SPACE_2) / 3.0;
            for (i, (g, t, d)) in steps.iter().enumerate() {
                let r = Rect::from_min_size(pos2(panel.left() + i as f32 * (sw + tokens::SPACE_2), steps_top), vec2(sw, 54.0));
                let resp = ui.interact(r, Id::NULL.with(("step", i)), Sense::click());
                ui.painter().rect(r, tokens::RADIUS_MD, if resp.hovered() { p.card } else { p.sidebar }, Stroke::new(1.0, p.border), StrokeKind::Inside);
                paint_glyph(ui, Rect::from_center_size(pos2(r.left() + 20.0, r.center().y), vec2(20.0, 20.0)), *g, p.accent_text);
                ui.painter().text(pos2(r.left() + 38.0, r.center().y - 8.0), Align2::LEFT_CENTER, *t, FontId::proportional(tokens::TEXT_BODY), p.text);
                ui.painter().text(pos2(r.left() + 38.0, r.center().y + 9.0), Align2::LEFT_CENTER, *d, FontId::proportional(tokens::TEXT_CAPTION), p.sub);
                a11y(&resp, t);
                if resp.clicked() {
                    match i {
                        0 => self.paste_from_clipboard(),
                        1 => self.open_grab(""),
                        _ => self.palette = Some(crate::palette::PaletteState::default()),
                    }
                }
            }
        } else {
            let link_rect = Rect::from_center_size(pos2(panel.center().x, steps_top + 10.0), vec2(320.0, 22.0));
            let gl = ui.put(link_rect, egui::Button::new(RichText::new("Or grab links from a web page…").color(p.accent_text).size(tokens::TEXT_LABEL)).frame(false));
            if gl.on_hover_text("List every file a web page links to, by type, and pick the ones you want").clicked() {
                self.open_grab("");
            }
        }
    }

    pub fn status_bar(&mut self, ui: &mut Ui, p: &Pal) {
        let rect = ui.max_rect();
        ui.painter().line_segment(
            [pos2(rect.left() + 17.0, rect.top() + 1.0), pos2(rect.right() - 17.0, rect.top() + 1.0)],
            Stroke::new(1.0, p.border),
        );
        let s = &self.st.settings;
        let label = match s.speed_mode {
            SpeedMode::None => "Unlimited".to_string(),
            SpeedMode::Manual => format!("DL: {} KB/s", s.manual_kbps),
            SpeedMode::Smart if self.smart_active() => format!("Smart: {} KB/s", s.smart_kbps),
            SpeedMode::Smart => "Smart (unlimited now)".to_string(),
        };
        let g = ui.painter().layout_no_wrap(label.clone(), FontId::proportional(14.0), p.text);
        let cy = rect.top() + 18.0;
        // The speed cat: sits still while nothing downloads, runs faster the faster it goes.
        let speed = self.preview_speed.unwrap_or_else(|| self.total_speed());
        let pace = cat_pace(speed, self.limit_bps);
        if pace > 0.0 {
            let dt = ui.input(|i| i.stable_dt).min(0.1);
            if self.st.settings.reduce_motion {
                self.cat_phase = 0.9; // a fixed mid-stride pose
            } else {
                self.cat_phase = (self.cat_phase + dt * (5.0 + 17.0 * pace)) % std::f32::consts::TAU;
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
            }
        }
        let cat_w = 30.0;
        let area = Rect::from_min_size(pos2(rect.left() + 13.0, cy - 12.0), vec2(cat_w + 8.0 + g.size().x, 24.0));
        let mood = if pace <= 0.0 {
            "resting".to_string()
        } else {
            format!("running at {}", fmt_speed(speed))
        };
        let resp = ui
            .interact(area, Id::NULL.with("speed_ctl"), Sense::click())
            .on_hover_text(format!("Speed limit — the cat is {} (it runs faster the faster you download)", mood));
        a11y(&resp, &format!("Speed limit: {}. Downloads {}", label, mood));
        if resp.hovered() {
            ui.painter().rect_filled(area.expand(2.0), tokens::RADIUS_MD, p.hover);
        }
        let cat_color = if p.dark { p.text } else { Color32::from_rgb(40, 52, 78) };
        paint_cat(ui, Rect::from_center_size(pos2(rect.left() + 17.0 + cat_w / 2.0, cy), vec2(cat_w, 22.0)), cat_color, p.accent, pace, self.cat_phase);
        let gh = g.size().y;
        ui.painter().galley(pos2(rect.left() + 21.0 + cat_w, cy - gh / 2.0), g, p.text);
        egui::Popup::menu(&resp).width(240.0).show(|ui| {
            let mut changed = false;
            {
                let s = &mut self.st.settings;
                changed |= ui.selectable_value(&mut s.speed_mode, SpeedMode::None, "No Limitations").clicked();
                changed |= ui.selectable_value(&mut s.speed_mode, SpeedMode::Manual, "Manual Speed Adjustment").clicked();
                changed |= ui.selectable_value(&mut s.speed_mode, SpeedMode::Smart, "Smart Speed Adjustment").clicked();
                ui.separator();
                ui.menu_button("Limit Download Speed to", |ui| {
                    for v in TASK_SPEED_MENU.iter().skip(1) {
                        if ui.selectable_label(s.speed_mode == SpeedMode::Manual && s.manual_kbps == *v, format!("{} KB/s", v)).clicked() {
                            s.manual_kbps = *v;
                            s.speed_mode = SpeedMode::Manual;
                            changed = true;
                            ui.close();
                        }
                    }
                });
            }
            if ui.button("Smart Speed Settings…").clicked() {
                self.prefs_tab = 1;
                self.show_prefs = true;
                ui.close();
            }
            if ui.button("Show Bandwidth Activity").clicked() {
                self.show_bandwidth = true;
                ui.close();
            }
            if changed {
                self.mark_dirty();
            }
        });

        let active = self.jobs.values().filter(|j| !j.seeding.load(std::sync::atomic::Ordering::Relaxed)).count();
        let up: u64 = self.jobs.values().map(|j| j.torrent.lock().unwrap().up_bps).sum();
        let queued = self.st.tasks.iter().filter(|t| t.status == Status::Queued).count();
        let mut parts: Vec<String> = Vec::new();
        if active > 0 {
            parts.push(format!("↓ {}", fmt_speed(self.total_speed())));
            parts.push(format!("{} active", active));
        }
        if up > 0 {
            parts.push(format!("↑ {}", fmt_speed(up as f64)));
        }
        if queued > 0 {
            parts.push(format!("{} waiting", queued));
        }
        if self.scheduler_active() {
            parts.push("Scheduler on".into());
        } else if self.st.settings.sched_enabled {
            parts.push("Scheduler waiting".into());
        }
        let tr = ui.painter().text(pos2(rect.right() - 18.0, cy), Align2::RIGHT_CENTER, parts.join("   ·   "), FontId::proportional(tokens::TEXT_SMALL), p.sub);
        if active > 0 && self.history.len() > 1 {
            let g = Rect::from_min_max(pos2(tr.left() - 96.0, cy - 8.0), pos2(tr.left() - 12.0, cy + 8.0));
            let recent: Vec<f64> = self.history.iter().rev().take(60).rev().copied().collect();
            let peak = recent.iter().cloned().fold(1.0, f64::max);
            let n = recent.len();
            let pts: Vec<_> = recent
                .iter()
                .enumerate()
                .map(|(i, v)| pos2(g.right() - (n - 1 - i) as f32 * g.width() / 59.0, g.bottom() - (*v / peak) as f32 * g.height()))
                .collect();
            ui.painter().add(egui::Shape::line(pts, Stroke::new(1.4, p.accent)));
            if ui.interact(g, Id::NULL.with("spark"), Sense::click()).on_hover_text("Bandwidth activity").clicked() {
                self.show_bandwidth = true;
            }
        }
    }
}
