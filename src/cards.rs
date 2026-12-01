//! Task cards (with multi-selection), their menus, and the task information window.

use crate::app::*;
use crate::model::*;
use crate::ui::{elide, paint_glyph, round_button, Glyph, Pal};
use egui::{pos2, vec2, Align2, Color32, FontId, Id, Rect, RichText, Sense, Stroke, StrokeKind, Ui};
use std::sync::atomic::Ordering;

pub fn status_color(s: Status, p: &Pal) -> Color32 {
    match s {
        Status::Active => p.accent,
        Status::Queued => p.warning,
        Status::Scheduled => p.violet,
        Status::Seeding => p.success,
        Status::Failed => p.danger,
        Status::Paused | Status::Finished => p.sub,
    }
}

pub fn ratio(sent: u64, size: u64) -> f64 {
    if size == 0 {
        0.0
    } else {
        sent as f64 / size as f64
    }
}

fn type_color(ext: &str) -> Color32 {
    match ext {
        "zip" | "rar" | "7z" | "gz" | "tar" | "dmg" | "pkg" | "exe" | "app" | "iso" | "bt" => Color32::from_rgb(20, 108, 196),
        "mp3" | "m4a" | "flac" | "wav" | "aac" | "ogg" | "wma" => Color32::from_rgb(196, 44, 98),
        "mp4" | "mkv" | "mov" | "avi" | "webm" | "m4v" | "wmv" | "flv" => Color32::from_rgb(132, 70, 200),
        "pdf" => Color32::from_rgb(196, 46, 38),
        "doc" | "docx" | "txt" | "xls" | "xlsx" | "odf" | "ppt" | "pptx" | "csv" => Color32::from_rgb(168, 96, 0),
        "jpg" | "jpeg" | "png" | "gif" | "bmp" | "webp" | "tiff" | "heic" | "svg" => Color32::from_rgb(18, 124, 72),
        _ => Color32::from_rgb(96, 106, 120),
    }
}

/// A document-shaped icon in the file type's colour, with a folded corner and its extension.
pub fn paint_file_icon(ui: &Ui, rect: Rect, ext: &str) {
    let p = ui.painter();
    let col = type_color(ext);
    let body = Rect::from_center_size(rect.center(), vec2(24.0, 29.0));
    p.rect_filled(body.translate(vec2(0.0, 1.0)), 4.0, Color32::from_black_alpha(22));
    p.rect_filled(body, 4.0, col);
    // Soft light on the top half.
    let top = Rect::from_min_max(body.min, pos2(body.right(), body.center().y));
    p.rect_filled(top, egui::CornerRadius { nw: 4, ne: 4, sw: 0, se: 0 }, Color32::from_white_alpha(28));
    let fold = 7.0;
    let tr = body.right_top();
    p.add(egui::Shape::convex_polygon(
        vec![pos2(tr.x - fold, tr.y), tr + vec2(0.0, fold), tr + vec2(-fold, fold)],
        Color32::from_white_alpha(120),
        Stroke::NONE,
    ));
    let label: String = if ext.is_empty() { "FILE".into() } else { ext.to_uppercase().chars().take(4).collect() };
    let size = if label.len() > 3 { 7.0 } else { 8.0 };
    p.text(pos2(body.center().x, body.bottom() - 8.0), Align2::CENTER_CENTER, label, FontId::proportional(size), Color32::WHITE);
}

/// Each thread's part drawn where it sits in the file.
pub fn paint_parts(ui: &Ui, bar: Rect, t: &Task, col: Color32, track: Color32) {
    let painter = ui.painter();
    painter.rect_filled(bar, bar.height() / 2.0, track);
    if t.total == 0 {
        return;
    }
    if t.is_done() {
        painter.rect_filled(bar, bar.height() / 2.0, col);
        return;
    }
    if t.torrent.is_some() {
        let r = Rect::from_min_max(bar.min, pos2(bar.left() + bar.width() * t.progress(), bar.bottom()));
        painter.rect_filled(r, bar.height() / 2.0, col);
        return;
    }
    for s in t.segments.iter().filter(|s| s.done > 0) {
        let a = s.start as f32 / t.total as f32;
        let b = ((s.start + s.done) as f32 / t.total as f32).min(1.0);
        let r = Rect::from_min_max(pos2(bar.left() + bar.width() * a, bar.top()), pos2(bar.left() + bar.width() * b, bar.bottom()));
        painter.rect_filled(r, bar.height() / 2.0, col);
    }
}

impl App {
    pub fn task_card(&mut self, ui: &mut Ui, id: u64, p: &Pal) {
        let Some(t) = self.task(id).cloned() else { return };
        let speed = self.speed_of(id);
        let job = self.jobs.get(&id).cloned();
        let w = ui.available_width() - 2.0;
        let compact = self.st.settings.compact;
        let (rect, resp) = ui.allocate_exact_size(vec2(w, self.row_height()), Sense::click());
        if self.kbd_scroll && self.selected == Some(id) {
            resp.scroll_to_me(None);
            self.kbd_scroll = false;
        }
        crate::ui::a11y(&resp, &format!("{}, {}", t.display_name(), t.status.label()));
        let picked = self.picked.contains(&id);
        let hovered = ui.rect_contains_pointer(rect);
        let painter = ui.painter();
        painter.rect_filled(rect.translate(vec2(0.0, 1.0)), 4.0, Color32::from_black_alpha(if hovered { 14 } else { 7 }));
        let border = if picked {
            p.accent.gamma_multiply(0.7)
        } else if hovered {
            p.sub.gamma_multiply(0.45)
        } else {
            p.border
        };
        painter.rect(rect, 4.0, if picked { p.card_sel } else { p.card }, Stroke::new(1.0, border), StrokeKind::Inside);
        if compact {
            paint_file_icon(ui, Rect::from_center_size(pos2(rect.left() + 27.0, rect.center().y), vec2(30.0, 31.0)), &t.extension());
        } else {
            paint_file_icon(ui, Rect::from_min_size(rect.min + vec2(12.0, 6.0), vec2(30.0, 31.0)), &t.extension());
        }

        let right_w = if hovered { 140.0 } else { 104.0 };
        let name_w = rect.width() - 53.0 - right_w;
        let finished = t.is_done();
        let name_font = FontId::proportional(if compact { 13.5 } else { 14.0 });
        // In compact rows the name gets about 55% of the line and the details follow it.
        let name_g = elide(ui, &t.display_name(), name_font, p.text, if compact { name_w * 0.55 } else { name_w });
        let name_size = name_g.size();
        let name_pos = if compact {
            pos2(rect.left() + 53.0, rect.center().y - name_size.y / 2.0 - 1.0)
        } else {
            pos2(rect.left() + 53.0, rect.top() + if finished { 6.0 } else { 4.5 })
        };
        ui.painter().galley(name_pos, name_g, p.text);

        let sub_text = match t.status {
            Status::Finished => {
                let mut s = fmt_bytes(t.total);
                if !t.hash_result.is_empty() {
                    s.push_str("  ·  checksum checked");
                }
                s
            }
            Status::Seeding => {
                let (up, peers) = job.as_ref().map(|j| { let l = j.torrent.lock().unwrap(); (l.up_bps, l.peers) }).unwrap_or_default();
                let sent = t.torrent.as_ref().map(|x| x.uploaded).unwrap_or(0);
                format!("{}  ·  ↑ {}  ·  ratio {:.2}  ·  {} peer{}", fmt_bytes(t.total), fmt_speed(up as f64), ratio(sent, t.total), peers, if peers == 1 { "" } else { "s" })
            }
            Status::Active => {
                let phase = job.as_ref().map(|j| j.phase.lock().unwrap().clone()).unwrap_or_default();
                let threads = job.as_ref().map(|j| j.active_threads.load(Ordering::Relaxed)).unwrap_or(0);
                if t.total > 0 && t.downloaded > 0 {
                    let left = if speed > 1.0 { t.total.saturating_sub(t.downloaded) as f64 / speed } else { f64::NAN };
                    format!(
                        "{} of {}  ·  {}  ·  {} left  ·  {} {}{}",
                        fmt_bytes(t.downloaded),
                        fmt_bytes(t.total),
                        fmt_speed(speed),
                        fmt_duration(left),
                        threads,
                        if t.torrent.is_some() { "peer" } else { "thread" },
                        if threads == 1 { "" } else { "s" }
                    )
                } else if t.downloaded > 0 {
                    format!("{}  ·  {}", fmt_bytes(t.downloaded), fmt_speed(speed))
                } else {
                    format!("{}…", phase)
                }
            }
            Status::Failed => t.error.clone(),
            Status::Queued if t.retry_at.is_some() => format!("{} — trying again soon", t.error),
            Status::Queued => {
                if t.total > 0 {
                    format!("{} of {}  ·  waiting for a free slot", fmt_bytes(t.downloaded), fmt_bytes(t.total))
                } else {
                    "Waiting for a free slot".to_string()
                }
            }
            Status::Scheduled => "Starts when the scheduler runs".to_string(),
            _ if t.total > 0 => format!("{} of {}", fmt_bytes(t.downloaded), fmt_bytes(t.total)),
            _ => t.url.clone(),
        };
        let sub_col = if t.status == Status::Failed || t.retry_at.is_some() { p.danger } else { p.sub };
        if compact {
            let x = name_pos.x + name_size.x + 12.0;
            let sub_g = elide(ui, &sub_text, FontId::proportional(11.5), sub_col, (rect.left() + 53.0 + name_w - x).max(20.0));
            let sh = sub_g.size().y;
            ui.painter().galley(pos2(x, rect.center().y - sh / 2.0 - 1.0), sub_g, sub_col);
        } else {
            let sub_g = elide(ui, &sub_text, FontId::proportional(11.5), sub_col, name_w);
            ui.painter().galley(pos2(rect.left() + 54.0, rect.top() + if finished { 23.5 } else { 21.0 }), sub_g, sub_col);
        }

        if !finished && (t.status == Status::Active || t.downloaded > 0) {
            let bar = if compact {
                Rect::from_min_max(pos2(rect.left() + 54.0, rect.bottom() - 4.5), pos2(rect.right() - 14.0, rect.bottom() - 2.0))
            } else {
                Rect::from_min_max(pos2(rect.left() + 54.0, rect.bottom() - 7.0), pos2(rect.right() - 14.0, rect.bottom() - 3.5))
            };
            let col = match t.status {
                Status::Active => p.accent,
                Status::Failed => p.danger,
                _ => p.sub.gamma_multiply(0.8),
            };
            paint_parts(ui, bar, &t, col, p.track);
            if t.status == Status::Active && t.total == 0 {
                // Size unknown: a sliding highlight shows it's working.
                let time = ui.input(|i| i.time) as f32;
                let x = bar.left() + ((time * 0.6).fract()) * (bar.width() - 60.0);
                ui.painter().rect_filled(Rect::from_min_size(pos2(x, bar.top()), vec2(60.0, bar.height())), 2.0, p.accent);
            }
        }

        let mut button_clicked = false;
        if hovered {
            let cy = if compact { rect.center().y - 1.0 } else { rect.top() + if finished { 21.5 } else { 17.0 } };
            let b3 = Rect::from_center_size(pos2(rect.right() - 22.0, cy), vec2(22.0, 22.0));
            let b2 = b3.translate(vec2(-27.0, 0.0));
            let b1 = b2.translate(vec2(-27.0, 0.0));
            let b0 = b1.translate(vec2(-27.0, 0.0));
            let star = if t.favorite { Glyph::StarFilled } else { Glyph::Star };
            let fav_tip = if t.favorite { "Remove from Favourites" } else { "Add to Favourites" };
            let fr = round_button(ui, b0, Id::NULL.with(("fav", id)), star, p, false);
            crate::ui::a11y(&fr, fav_tip);
            if fr.on_hover_text(fav_tip).clicked() {
                button_clicked = true;
                self.toggle_favorite(&[id]);
            }
            if round_button(ui, b3, Id::NULL.with(("info", id)), Glyph::Info, p, false).on_hover_text("Get Info").clicked() {
                button_clicked = true;
                self.info_task = Some(id);
            }
            if round_button(ui, b2, Id::NULL.with(("reveal", id)), Glyph::Folder, p, false).on_hover_text("Show in Finder").clicked() {
                button_clicked = true;
                reveal(&t.final_path());
            }
            let (g, tip) = match t.status {
                Status::Active | Status::Queued | Status::Seeding => (Glyph::Pause, "Stop"),
                Status::Finished => (Glyph::Retry, "Download again"),
                Status::Failed => (Glyph::Retry, "Try again"),
                _ => (Glyph::Play, "Start"),
            };
            if round_button(ui, b1, Id::NULL.with(("act", id)), g, p, true).on_hover_text(tip).clicked() {
                button_clicked = true;
                match t.status {
                    Status::Active | Status::Queued | Status::Seeding => self.stop_task(id),
                    Status::Finished => self.redownload(id),
                    _ => self.start_task(id),
                }
            }
        } else {
            let (status_text, col) = match t.status {
                Status::Active if t.total > 0 => (format!("{:.0}%", t.progress() * 100.0), p.accent),
                s => (s.label().to_string(), status_color(s, p)),
            };
            let y = if compact { rect.center().y - 1.0 } else { rect.top() + if finished { 21.5 } else { 17.5 } };
            let sr = ui.painter().text(pos2(rect.right() - 15.0, y), Align2::RIGHT_CENTER, status_text, FontId::proportional(12.5), col);
            if t.favorite {
                paint_glyph(ui, Rect::from_center_size(pos2(sr.left() - 12.0, y), vec2(16.0, 16.0)), Glyph::StarFilled, p.warning);
            }
        }

        if resp.clicked() && !button_clicked {
            let m = ui.input(|i| i.modifiers);
            if m.command {
                if !self.picked.remove(&id) {
                    self.picked.insert(id);
                }
            } else if m.shift && self.selected.is_some() {
                let order = self.visible_ids();
                let a = order.iter().position(|x| Some(*x) == self.selected);
                let b = order.iter().position(|x| *x == id);
                if let (Some(a), Some(b)) = (a, b) {
                    let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
                    self.picked = order[lo..=hi].iter().copied().collect();
                }
            } else {
                self.picked.clear();
                self.picked.insert(id);
            }
            if !m.shift {
                self.selected = Some(id);
            }
        }
        if resp.secondary_clicked() && !self.picked.contains(&id) {
            self.picked.clear();
            self.picked.insert(id);
            self.selected = Some(id);
        }
        if resp.double_clicked() && !button_clicked {
            match t.status {
                Status::Finished => open_file(&t.final_path()),
                Status::Active | Status::Queued | Status::Seeding => self.stop_task(id),
                _ => self.start_task(id),
            }
        }
        resp.context_menu(|ui| {
            let targets = self.targets(id);
            if targets.len() > 1 {
                self.many_menu(ui, &targets);
            } else {
                self.task_menu(ui, &t);
            }
        });
    }

    fn many_menu(&mut self, ui: &mut Ui, ids: &[u64]) {
        ui.label(RichText::new(format!("{} downloads selected", ids.len())).small().weak());
        if ui.button("Add to / Remove from Favourites").clicked() {
            self.toggle_favorite(ids);
            ui.close();
        }
        if ui.button("Start Selected").clicked() {
            for id in ids {
                self.start_task(*id);
            }
            ui.close();
        }
        if ui.button("Stop Selected").clicked() {
            for id in ids {
                self.stop_task(*id);
            }
            ui.close();
        }
        if ui.button("Copy Links").clicked() {
            let links: Vec<String> = ids.iter().filter_map(|id| self.task(*id).map(|t| t.url.clone())).collect();
            ui.ctx().copy_text(links.join("\n"));
            ui.close();
        }
        ui.menu_button("Limit Download Speed to", |ui| {
            for v in TASK_SPEED_MENU {
                let label = if v == 0 { "Unlimited".to_string() } else { format!("{} KB/s", v) };
                if ui.button(label).clicked() {
                    for id in ids {
                        if let Some(tm) = self.task_mut(*id) {
                            tm.speed_limit = v;
                        }
                        if let Some(j) = self.jobs.get(id) {
                            j.limiter.set_rate(v * 1024);
                        }
                    }
                    self.mark_dirty();
                    ui.close();
                }
            }
        });
        if ui.button("Move to Top").clicked() {
            for id in ids.iter().rev() {
                self.move_task(*id, MoveTo::Top);
            }
            ui.close();
        }
        ui.separator();
        if ui.button("Remove Selected from List").clicked() {
            self.remove_with_undo(ids);
            ui.close();
        }
        if ui.button("Delete Selected with Files").clicked() {
            self.confirm_delete = Some((ids.to_vec(), true));
            ui.close();
        }
    }

    fn task_menu(&mut self, ui: &mut Ui, t: &Task) {
        let id = t.id;
        match t.status {
            Status::Active | Status::Queued | Status::Seeding => {
                if ui.button("Stop").clicked() {
                    self.stop_task(id);
                    ui.close();
                }
            }
            Status::Finished => {
                if ui.button("Open").clicked() {
                    open_file(&t.final_path());
                    ui.close();
                }
            }
            Status::Failed => {
                if ui.button("Try Again").clicked() {
                    self.start_task(id);
                    ui.close();
                }
            }
            _ => {
                if ui.button("Start").clicked() {
                    self.start_task(id);
                    ui.close();
                }
            }
        }
        if ui.button("Show in Finder").clicked() {
            reveal(&t.final_path());
            ui.close();
        }
        if ui.button("Get Info").clicked() {
            self.info_task = Some(id);
            ui.close();
        }
        if ui.button(if t.favorite { "Remove from Favourites" } else { "Add to Favourites" }).clicked() {
            self.toggle_favorite(&[id]);
            ui.close();
        }
        if ui.button("Edit Task…").clicked() {
            self.form = self.form_for_task(id);
            ui.close();
        }
        if ui.button("Copy Link").clicked() {
            ui.ctx().copy_text(t.url.clone());
            ui.close();
        }
        ui.menu_button("Limit Download Speed to", |ui| {
            for v in TASK_SPEED_MENU {
                let label = if v == 0 { "Unlimited".to_string() } else { format!("{} KB/s", v) };
                if ui.selectable_label(t.speed_limit == v, label).clicked() {
                    if let Some(tm) = self.task_mut(id) {
                        tm.speed_limit = v;
                    }
                    if let Some(j) = self.jobs.get(&id) {
                        j.limiter.set_rate(v * 1024);
                    }
                    self.mark_dirty();
                    ui.close();
                }
            }
        });
        ui.menu_button("Move", |ui| {
            for (l, m) in [("Move to Top", MoveTo::Top), ("Move Up", MoveTo::Up), ("Move Down", MoveTo::Down), ("Move to Bottom", MoveTo::Bottom)] {
                if ui.button(l).clicked() {
                    self.move_task(id, m);
                    ui.close();
                }
            }
        });
        if t.is_done() && crate::extras::is_zip(&t.final_path()) {
            let busy = self.extras.unpacking.contains(&id);
            if ui.add_enabled(!busy, egui::Button::new(if busy { "Extracting…" } else { "Extract Zip" })).clicked() {
                self.extract_task(id);
                ui.close();
            }
        }
        if t.is_done() {
            ui.menu_button("Verify Checksum", |ui| {
                if ui.button("SHA-256").clicked() {
                    self.verify_hash(id, HashKind::Sha256);
                    ui.close();
                }
                if ui.button("MD5").clicked() {
                    self.verify_hash(id, HashKind::Md5);
                    ui.close();
                }
            });
        }
        if !matches!(t.status, Status::Active | Status::Seeding) && ui.button(if t.torrent.is_some() { "Check and Download Again" } else { "Download Again" }).clicked() {
            self.redownload(id);
            ui.close();
        }
        ui.separator();
        if ui.button("Remove from List").clicked() {
            self.remove_with_undo(&[id]);
            ui.close();
        }
        if ui.button("Delete with File…").clicked() {
            self.confirm_delete = Some((vec![id], true));
            ui.close();
        }
    }

    /// The Get Info window: everything about one download, its thread map and its messages.
    pub fn info_window(&mut self, ctx: &egui::Context, p: &Pal) {
        let Some(id) = self.info_task else { return };
        let Some(t) = self.task(id).cloned() else {
            self.info_task = None;
            return;
        };
        let speed = self.speed_of(id);
        let threads = self.jobs.get(&id).map(|j| j.active_threads.load(Ordering::Relaxed)).unwrap_or(0);
        let mut open = true;
        let mut action: Option<&str> = None;
        let job_now = self.jobs.get(&id).cloned();
        let mut file_change: Option<Vec<bool>> = None;
        egui::Window::new("Download Info")
            .id(Id::NULL.with("info_window"))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(470.0)
            .vscroll(true)
            .max_height(ctx.content_rect().height() - 90.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(34.0, 36.0), Sense::hover());
                    paint_file_icon(ui, r, &t.extension());
                    ui.vertical(|ui| {
                        ui.label(RichText::new(t.display_name()).size(15.0).strong());
                        ui.label(RichText::new(t.status.label()).color(status_color(t.status, p)));
                    });
                });
                ui.add_space(4.0);
                let (bar, _) = ui.allocate_exact_size(vec2(ui.available_width(), 10.0), Sense::hover());
                paint_parts(ui, bar, &t, status_color(t.status, p), p.track);
                let parts = t.segments.len();
                ui.label(
                    RichText::new(if parts > 1 {
                        format!("Split into {} parts{}", parts, if threads > 0 { format!(" · {} working now", threads) } else { String::new() })
                    } else if t.is_done() {
                        "Complete".to_string()
                    } else {
                        "One part".to_string()
                    })
                    .small()
                    .weak(),
                );
                ui.add_space(4.0);
                egui::Grid::new("info_grid").num_columns(2).spacing(vec2(12.0, 5.0)).show(ui, |ui| {
                    let row = |ui: &mut Ui, k: &str, v: String| {
                        ui.label(RichText::new(k).weak());
                        ui.add(egui::Label::new(v).wrap());
                        ui.end_row();
                    };
                    row(ui, "Link:", t.url.clone());
                    row(ui, "Saved to:", t.final_path().display().to_string());
                    row(
                        ui,
                        "Size:",
                        if t.total > 0 { format!("{} of {}", fmt_bytes(t.downloaded.min(t.total)), fmt_bytes(t.total)) } else { "unknown yet".into() },
                    );
                    if t.status == Status::Active {
                        row(ui, "Speed:", fmt_speed(speed));
                    }
                    if t.avg_speed > 0.0 {
                        row(ui, "Average speed:", fmt_speed(t.avg_speed));
                    }
                    if t.elapsed_secs > 0.5 {
                        row(ui, "Time spent:", fmt_duration(t.elapsed_secs));
                    }
                    if t.torrent.is_none() {
                        row(ui, "Threads:", format!("up to {}", t.threads));
                    }
                    if !t.segments.is_empty() {
                        row(ui, "Resuming:", if t.ranges { "supported by the server".into() } else { "not supported by the server".into() });
                    }
                    row(ui, "Speed limit:", if t.speed_limit == 0 { "none".into() } else { format!("{} KB/s", t.speed_limit) });
                    let added = chrono::DateTime::from_timestamp(t.created, 0)
                        .map(|d| d.with_timezone(&chrono::Local).format("%d %b %Y, %H:%M").to_string())
                        .unwrap_or_default();
                    row(ui, "Added:", added);
                    if let Some(c) = t.completed.and_then(|c| chrono::DateTime::from_timestamp(c, 0)) {
                        row(ui, "Finished:", c.with_timezone(&chrono::Local).format("%d %b %Y, %H:%M").to_string());
                    }
                    if !t.tags.is_empty() {
                        row(ui, "Tags:", t.tags.join(", "));
                    }
                    if !t.description.is_empty() {
                        row(ui, "Description:", t.description.clone());
                    }
                    if !t.hash_result.is_empty() {
                        row(ui, "Checksum:", t.hash_result.clone());
                    }
                    if t.retries > 0 {
                        row(ui, "Retries:", t.retries.to_string());
                    }
                    if !t.error.is_empty() {
                        row(ui, "Last problem:", t.error.clone());
                    }
                });
                if t.torrent.is_some() {
                    crate::torrentui::info_section(ui, &t, job_now.as_ref(), p, &mut file_change);
                }
                ui.add_space(6.0);
                egui::CollapsingHeader::new("Messages").default_open(false).show(ui, |ui| {
                    egui::ScrollArea::vertical().max_height(120.0).stick_to_bottom(true).show(ui, |ui| {
                        for l in self.log.iter().filter(|l| l.task == id) {
                            ui.label(RichText::new(format!("{}  {}", l.time, l.text)).monospace().size(11.0));
                        }
                    });
                });
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    match t.status {
                        Status::Active | Status::Queued | Status::Seeding => {
                            if ui.button("Stop").clicked() {
                                action = Some("stop");
                            }
                        }
                        Status::Finished => {
                            if ui.button("Open").clicked() {
                                action = Some("open");
                            }
                        }
                        _ => {
                            if ui.button("Start").clicked() {
                                action = Some("start");
                            }
                        }
                    }
                    if ui.button("Show in Finder").clicked() {
                        action = Some("reveal");
                    }
                    if ui.button("Copy Link").clicked() {
                        ui.ctx().copy_text(t.url.clone());
                    }
                    if ui.button("Edit…").clicked() {
                        action = Some("edit");
                    }
                });
            });
        if let Some(w) = file_change {
            self.choose_torrent_files(id, w);
        }
        match action {
            Some("stop") => self.stop_task(id),
            Some("start") => self.start_task(id),
            Some("open") => open_file(&t.final_path()),
            Some("reveal") => reveal(&t.final_path()),
            Some("edit") => self.form = self.form_for_task(id),
            _ => {}
        }
        if !open {
            self.info_task = None;
        }
    }
}
