//! Torrent windows: adding a .torrent file (with a choice of files), the torrent part of
//! Get Info, and the Torrents preferences.

use crate::app::*;
use crate::cards::ratio;
use crate::engine::Job;
use crate::features::ToastKind;
use crate::model::*;
use crate::torrent::{self, Meta};
use crate::ui::{primary_button, Pal};
use egui::{vec2, Align, Align2, Layout, RichText, Ui};
use std::path::Path;
use std::sync::atomic::Ordering;
use std::sync::Arc;

pub struct AddTorrent {
    pub meta: Meta,
    pub bytes: Vec<u8>,
    pub wanted: Vec<bool>,
    pub folder: String,
    pub start: bool,
    pub error: String,
}

impl AddTorrent {
    pub fn chosen_bytes(&self) -> u64 {
        self.meta.files.iter().zip(&self.wanted).filter(|(_, w)| **w).map(|(f, _)| f.len).sum()
    }
}

impl App {
    pub fn pick_torrent_file(&mut self) {
        if let Some(p) = rfd::FileDialog::new().add_filter("Torrent", &["torrent"]).pick_file() {
            self.open_torrent_file(&p);
        }
    }

    pub fn open_torrent_file(&mut self, path: &Path) {
        if std::fs::metadata(path).map(|m| m.len() > 20_000_000).unwrap_or(false) {
            self.toast(ToastKind::Warning, "That torrent file is larger than 20 MB, so it wasn't read.");
            return;
        }
        match std::fs::read(path) {
            Ok(b) => self.open_torrent_bytes(b),
            Err(e) => self.toast(ToastKind::Error, format!("Couldn't open the file: {}", e)),
        }
    }

    pub fn open_torrent_bytes(&mut self, bytes: Vec<u8>) {
        match torrent::parse(&bytes) {
            Ok(meta) => {
                if let Some(t) = self.st.tasks.iter().find(|t| t.torrent.as_ref().map(|x| x.hash == meta.hash).unwrap_or(false)) {
                    let msg = format!("This torrent is already in your list: {}", t.display_name());
                    self.toast(ToastKind::Warning, msg);
                    return;
                }
                let wanted = vec![true; meta.files.len()];
                let folder = self.st.settings.download_folder.clone();
                self.add_torrent = Some(AddTorrent { meta, bytes, wanted, folder, start: true, error: String::new() });
            }
            Err(e) => self.toast(ToastKind::Error, e),
        }
    }

    /// Put the torrent in the list. Its contents are kept so it can resume after a restart.
    pub fn add_torrent_task(&mut self, a: &AddTorrent) -> Result<u64, String> {
        if !a.wanted.iter().any(|w| *w) {
            return Err("Choose at least one file.".into());
        }
        if a.folder.trim().is_empty() {
            return Err("Choose a folder to save to.".into());
        }
        if self.screenshot.is_none() {
            torrent::save_torrent(&torrent::saved_path(&a.meta.hash), &a.bytes)?;
        }
        let id = self.st.next_id;
        self.st.next_id += 1;
        let mut t = Task::new(id, a.meta.magnet(), a.folder.clone());
        t.name = a.meta.name.clone();
        t.total = a.chosen_bytes();
        t.status = if a.start { Status::Queued } else { Status::Paused };
        let biggest = a.meta.files.iter().zip(&a.wanted).filter(|x| *x.1).max_by_key(|x| x.0.len).map(|x| x.0.path.clone()).unwrap_or_default();
        t.tags = self.auto_tags(&biggest);
        t.torrent = Some(TorrentInfo {
            hash: a.meta.hash.clone(),
            multi: a.meta.multi,
            files: a.meta.files.iter().zip(&a.wanted).map(|(f, w)| TorrentFile { path: f.path.clone(), len: f.len, wanted: *w }).collect(),
            ..Default::default()
        });
        self.push_activity(ActivityKind::Added, format!("Added {}", t.name), Some(id));
        self.st.tasks.push(t);
        self.st.settings.onboarded = true;
        self.clear_filters();
        self.selected = Some(id);
        self.picked = [id].into_iter().collect();
        self.mark_dirty();
        Ok(id)
    }

    /// Change which of a torrent's files to download, running or not.
    pub fn choose_torrent_files(&mut self, id: u64, wanted: Vec<bool>) {
        if !wanted.iter().any(|w| *w) {
            self.toast(ToastKind::Warning, "Keep at least one file selected.");
            return;
        }
        let mut needs_start = false;
        if let Some(t) = self.task_mut(id) {
            let mut grew = false;
            if let Some(info) = t.torrent.as_mut() {
                for (f, w) in info.files.iter_mut().zip(&wanted) {
                    grew |= *w && !f.wanted;
                    f.wanted = *w;
                }
            }
            if t.is_done() && grew {
                // More to fetch: it goes back to the queue.
                t.status = Status::Queued;
                needs_start = true;
            }
        }
        if let Some(j) = self.jobs.get(&id) {
            if needs_start {
                j.stop.store(true, Ordering::Relaxed);
            } else {
                *j.want.lock().unwrap() = Some(wanted.iter().enumerate().filter(|x| *x.1).map(|x| x.0).collect());
            }
        }
        self.mark_dirty();
    }

    pub fn add_torrent_window(&mut self, ctx: &egui::Context, p: &Pal) {
        let Some(mut a) = self.add_torrent.take() else { return };
        let (mut open, mut add, mut cancel) = (true, false, false);
        egui::Window::new("Add Torrent")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(520.0)
            .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
            .show(ctx, |ui| {
                ui.label(RichText::new(&a.meta.name).size(15.0).strong());
                let n = a.wanted.iter().filter(|w| **w).count();
                ui.horizontal(|ui| {
                    ui.label(RichText::new(format!("{} of {} files · {}", n, a.wanted.len(), fmt_bytes(a.chosen_bytes()))).color(p.sub));
                    if a.wanted.len() > 1 {
                        if ui.small_button("All").clicked() {
                            a.wanted.iter_mut().for_each(|w| *w = true);
                        }
                        if ui.small_button("None").clicked() {
                            a.wanted.iter_mut().for_each(|w| *w = false);
                        }
                    }
                });
                file_list(ui, &a.meta.files.iter().map(|f| (f.path.clone(), f.len)).collect::<Vec<_>>(), &mut a.wanted, None, 180.0);
                ui.horizontal(|ui| {
                    ui.label("Save to:");
                    ui.add(egui::TextEdit::singleline(&mut a.folder).desired_width(330.0));
                    if ui.button("Choose…").clicked() {
                        if let Some(d) = rfd::FileDialog::new().set_directory(expand_home(&a.folder)).pick_folder() {
                            a.folder = d.display().to_string();
                        }
                    }
                });
                ui.checkbox(&mut a.start, "Start now");
                ui.label(RichText::new("Other people in the swarm can see your internet address. Pieces you have are shared with them.").small().weak());
                if !a.error.is_empty() {
                    ui.colored_label(p.danger, &a.error);
                }
                ui.allocate_ui_with_layout(vec2(ui.available_width(), 30.0), Layout::right_to_left(Align::Center), |ui| {
                    if ui.add_enabled(n > 0, primary_button("Add Torrent", p)).clicked() {
                        add = true;
                    }
                    if ui.add(egui::Button::new("Cancel").min_size(vec2(80.0, 28.0))).clicked() {
                        cancel = true;
                    }
                });
            });
        if add {
            match self.add_torrent_task(&a) {
                Ok(_) => return,
                Err(e) => a.error = e,
            }
        }
        if open && !cancel {
            self.add_torrent = Some(a);
        }
    }
}

/// Files with checkboxes and sizes; `done` adds how much of each is here. True when changed.
fn file_list(ui: &mut Ui, files: &[(String, u64)], wanted: &mut [bool], done: Option<&[u64]>, height: f32) -> bool {
    let mut changed = false;
    egui::ScrollArea::vertical().id_salt("torrent_files").max_height(height).show_rows(ui, 22.0, files.len(), |ui, range| {
        for i in range {
            let (path, len) = &files[i];
            ui.horizontal(|ui| {
                changed |= ui.checkbox(&mut wanted[i], "").on_hover_text("Download this file").changed();
                let pct = done.and_then(|d| d.get(i)).map(|d| if *len == 0 { 100 } else { (d * 100 / len).min(100) });
                let right = match pct {
                    Some(x) => format!("{}%  ·  {}", x, fmt_bytes(*len)),
                    None => fmt_bytes(*len),
                };
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(RichText::new(right).small().weak());
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        ui.add(egui::Label::new(path.as_str()).truncate());
                    });
                });
            });
        }
    });
    changed
}

pub fn info_section(ui: &mut Ui, t: &Task, job: Option<&Arc<Job>>, p: &Pal, change: &mut Option<Vec<bool>>) {
    let Some(info) = &t.torrent else { return };
    let live = job.map(|j| j.torrent.lock().unwrap().clone()).unwrap_or_default();
    ui.add_space(4.0);
    ui.label(RichText::new("Torrent").strong());
    ui.label(
        RichText::new(format!(
            "{} peers connected  ·  ↓ {}  ·  ↑ {}  ·  shared {} (ratio {:.2})",
            live.peers,
            fmt_speed(live.down_bps as f64),
            fmt_speed(live.up_bps as f64),
            fmt_bytes(info.uploaded),
            ratio(info.uploaded, t.total)
        ))
        .color(p.sub),
    );
    if !info.hash.is_empty() {
        ui.label(RichText::new(&info.hash).monospace().small().color(p.sub));
    }
    if info.files.is_empty() {
        ui.label(RichText::new("The list of files appears once someone sharing this torrent is found.").color(p.sub));
        return;
    }
    let mut wanted: Vec<bool> = info.files.iter().map(|f| f.wanted).collect();
    let files: Vec<(String, u64)> = info.files.iter().map(|f| (f.path.clone(), f.len)).collect();
    let done = (!live.file_done.is_empty()).then_some(live.file_done.as_slice());
    if file_list(ui, &files, &mut wanted, done, 120.0) {
        *change = Some(wanted);
    }
}

pub fn prefs_tab(ui: &mut Ui, s: &mut Settings) {
    ui.checkbox(&mut s.bt_seed, "Keep sharing (seeding) after a torrent finishes");
    ui.horizontal(|ui| {
        ui.label("Stop sharing at ratio:");
        ui.add_enabled(s.bt_seed, egui::DragValue::new(&mut s.bt_ratio).range(0.0..=100.0).speed(0.1).max_decimals(1));
        ui.label(RichText::new("(0 = never stop)").small().weak());
    });
    ui.horizontal(|ui| {
        ui.label("Torrents resumed for sharing at once:");
        ui.add(egui::DragValue::new(&mut s.bt_max_seeds).range(0..=50));
    });
    ui.horizontal(|ui| {
        ui.label("Limit upload speed to:");
        ui.add(egui::DragValue::new(&mut s.bt_up_kbps).range(0..=1_000_000));
        ui.label("KB/s");
        ui.label(RichText::new("(0 = unlimited)").small().weak());
    });
    ui.horizontal(|ui| {
        ui.checkbox(&mut s.bt_watch, "Add new .torrent files from:");
        ui.add_enabled(s.bt_watch, egui::TextEdit::singleline(&mut s.bt_watch_folder).desired_width(170.0).hint_text("Choose a folder"));
        if ui.add_enabled(s.bt_watch, egui::Button::new("Choose…")).clicked() {
            if let Some(d) = rfd::FileDialog::new().pick_folder() {
                s.bt_watch_folder = d.display().to_string();
            }
        }
    });
    ui.separator();
    ui.label(RichText::new("Network — applies the next time CatFetcher opens").small().weak());
    ui.horizontal(|ui| {
        ui.label("Incoming port:");
        ui.add(egui::DragValue::new(&mut s.bt_port).range(1024..=65535));
        ui.label("Peers per torrent:");
        ui.add(egui::DragValue::new(&mut s.bt_peers).range(1..=500));
    });
    ui.checkbox(&mut s.bt_dht, "Find peers without a tracker (DHT)");
    ui.checkbox(&mut s.bt_lsd, "Find peers on this local network");
    ui.checkbox(&mut s.bt_upnp, "Ask the router to open the port (UPnP)");
    ui.label(RichText::new("Anyone in a torrent's swarm can see your internet address.").small().weak());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> App {
        let mut a = App::new(Some(std::path::PathBuf::from("/nonexistent/never-written.png")));
        a.st.tasks.clear();
        a
    }

    fn add(a: &mut App) -> u64 {
        let meta = Meta {
            hash: "cab507494d02ebb1178b38f2e9d7be299c86b862".into(),
            name: "Pack".into(),
            files: vec![torrent::MetaFile { path: "a.mp3".into(), len: 10 }, torrent::MetaFile { path: "b.txt".into(), len: 90 }],
            multi: true,
        };
        let t = AddTorrent { meta, bytes: vec![], wanted: vec![true, false], folder: "~/Downloads".into(), start: true, error: String::new() };
        a.add_torrent_task(&t).unwrap()
    }

    #[test]
    fn torrent_joins_the_list_and_files_can_change() {
        let mut a = app();
        let id = add(&mut a);
        let t = a.task(id).unwrap();
        assert!(t.status == Status::Queued && t.total == 10 && t.tags == ["music"]);
        // The same magnet again is a duplicate.
        let mut f = a.blank_form(t.url.clone());
        f.start = StartMode::Manually;
        a.apply_form(f);
        assert_eq!(a.st.tasks.len(), 1);
        // Can't unselect everything; asking for more puts a finished torrent back in the queue.
        a.choose_torrent_files(id, vec![false, false]);
        assert!(a.task(id).unwrap().torrent.as_ref().unwrap().files[0].wanted);
        a.task_mut(id).unwrap().status = Status::Finished;
        a.choose_torrent_files(id, vec![true, true]);
        assert_eq!(a.task(id).unwrap().status, Status::Queued);
    }

    #[test]
    fn stopping_a_seed_leaves_it_finished_and_limits_are_shared() {
        let mut a = app();
        let id = add(&mut a);
        a.task_mut(id).unwrap().status = Status::Seeding;
        assert!(a.task(id).unwrap().is_done() && Filter::Finished.matches(Status::Seeding) && Filter::Seeding.matches(Status::Seeding));
        a.stop_task(id);
        assert_eq!(a.task(id).unwrap().status, Status::Finished);
        assert_eq!(split_limit(0, 1, 1), (0, 0));
        assert_eq!(split_limit(1000, 2, 0), (1000, 1000));
        assert_eq!(split_limit(1000, 1, 3), (250, 750));
    }
}
