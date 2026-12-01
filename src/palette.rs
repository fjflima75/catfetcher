//! Command palette (⌘K): type a few letters of any action, view, tag or download and press Return.

use crate::app::*;
use crate::features::{fuzzy_score, View};
use crate::model::*;
use crate::ui::Pal;
use egui::{pos2, vec2, Align2, Color32, FontId, Id, Key, Sense, Stroke, StrokeKind};

#[derive(Default)]
pub struct PaletteState {
    pub query: String,
    pub sel: usize,
    pub focused: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Cmd {
    NewTask,
    PasteClipboard,
    GrabLinks,
    OpenTorrent,
    CreateTorrent(bool),
    ImportLinks,
    ExportLinks,
    StartAll,
    StopAll,
    RetryFailed,
    RemoveFinished,
    Filter(Filter),
    Favorites,
    Insights,
    Tag(String),
    SavedView(usize),
    Prefs,
    Log,
    Bandwidth,
    Activity,
    ToggleSidebar,
    ToggleCompact,
    Appearance(Appearance),
    OpenTask(u64),
}

pub struct Entry {
    pub cmd: Cmd,
    pub label: String,
    pub section: &'static str,
    pub keys: &'static str,
}

impl App {
    fn palette_entries(&self) -> Vec<Entry> {
        let mut v = Vec::new();
        let mut add = |cmd: Cmd, label: &str, section: &'static str, keys: &'static str| {
            v.push(Entry { cmd, label: label.to_string(), section, keys });
        };
        add(Cmd::NewTask, "New download…", "Actions", "⌘N");
        add(Cmd::PasteClipboard, "Add links from clipboard", "Actions", "⌘V");
        add(Cmd::GrabLinks, "Grab links from a web page…", "Actions", "⇧⌘G");
        add(Cmd::OpenTorrent, "Open a torrent file…", "Actions", "⌘O");
        add(Cmd::CreateTorrent(false), "Create a torrent from a file…", "Actions", "");
        add(Cmd::CreateTorrent(true), "Create a torrent from a folder…", "Actions", "");
        add(Cmd::ImportLinks, "Import links from a file…", "Actions", "");
        add(Cmd::ExportLinks, "Export all links to Downloads", "Actions", "");
        add(Cmd::StartAll, "Resume all downloads", "Actions", "");
        add(Cmd::StopAll, "Pause all downloads", "Actions", "");
        add(Cmd::RetryFailed, "Try failed downloads again", "Actions", "");
        add(Cmd::RemoveFinished, "Clear finished downloads from the list", "Actions", "");
        for f in Filter::ALL {
            let label = format!("Show {}", f.label());
            add(Cmd::Filter(f), &label, "Go to", "");
        }
        add(Cmd::Favorites, "Show Favourites", "Go to", "");
        add(Cmd::Insights, "Show Insights", "Go to", "⌘2");
        add(Cmd::Activity, "Show recent activity", "Go to", "");
        add(Cmd::Prefs, "Preferences…", "App", "⌘,");
        add(Cmd::Log, "Message log", "App", "");
        add(Cmd::Bandwidth, "Bandwidth activity", "App", "");
        add(Cmd::ToggleSidebar, "Show or hide the sidebar", "App", "⌘\\");
        add(Cmd::ToggleCompact, "Switch row density", "App", "");
        add(Cmd::Appearance(Appearance::Light), "Appearance: Light", "App", "");
        add(Cmd::Appearance(Appearance::Dark), "Appearance: Dark", "App", "");
        add(Cmd::Appearance(Appearance::System), "Appearance: Match system", "App", "");
        for t in &self.st.settings.tags {
            v.push(Entry { cmd: Cmd::Tag(t.name.clone()), label: format!("Tag: {}", t.name), section: "Tags", keys: "" });
        }
        for (i, sv) in self.st.settings.saved_views.iter().enumerate() {
            v.push(Entry { cmd: Cmd::SavedView(i), label: format!("View: {}", sv.name), section: "Saved views", keys: "" });
        }
        for t in self.st.tasks.iter().rev().take(300) {
            v.push(Entry { cmd: Cmd::OpenTask(t.id), label: t.display_name(), section: "Downloads", keys: "" });
        }
        v
    }

    pub fn run_cmd(&mut self, ctx: &egui::Context, cmd: Cmd) {
        match cmd {
            Cmd::NewTask => self.form = Some(self.blank_form(String::new())),
            Cmd::PasteClipboard => self.paste_from_clipboard(),
            Cmd::GrabLinks => self.open_grab(""),
            Cmd::OpenTorrent => self.pick_torrent_file(),
            Cmd::CreateTorrent(folder) => self.open_create_torrent(folder),
            Cmd::ImportLinks => self.import_links_file(),
            Cmd::ExportLinks => match self.export_list() {
                Some(p) => self.toast(crate::features::ToastKind::Success, format!("Saved {}", p.display())),
                None => self.toast(crate::features::ToastKind::Error, "Couldn't save the list of links."),
            },
            Cmd::StartAll => self.start_all(),
            Cmd::StopAll => self.stop_all(),
            Cmd::RetryFailed => self.retry_failed(),
            Cmd::RemoveFinished => {
                let ids: Vec<u64> = self.st.tasks.iter().filter(|t| t.status == Status::Finished).map(|t| t.id).collect();
                if ids.is_empty() {
                    self.note("No finished downloads to clear.");
                } else {
                    self.remove_with_undo(&ids);
                }
            }
            Cmd::Filter(f) => {
                self.filter = f;
                self.only_fav = false;
                self.view = View::List;
            }
            Cmd::Favorites => {
                self.filter = Filter::All;
                self.only_fav = true;
                self.view = View::List;
            }
            Cmd::Insights => self.view = View::Insights,
            Cmd::Tag(t) => {
                self.tag_filter = Some(t);
                self.view = View::List;
            }
            Cmd::SavedView(i) => {
                if let Some(v) = self.st.settings.saved_views.get(i).cloned() {
                    self.apply_saved_view(&v);
                }
            }
            Cmd::Prefs => self.show_prefs = true,
            Cmd::Log => self.show_log = true,
            Cmd::Bandwidth => self.show_bandwidth = true,
            Cmd::Activity => {
                self.show_activity = true;
                self.unread = 0;
            }
            Cmd::ToggleSidebar => {
                self.st.settings.sidebar_open = !self.st.settings.sidebar_open;
                self.mark_dirty();
            }
            Cmd::ToggleCompact => {
                self.st.settings.compact = !self.st.settings.compact;
                self.mark_dirty();
            }
            Cmd::Appearance(a) => {
                self.st.settings.appearance = Some(a);
                self.refresh_style(ctx);
                self.mark_dirty();
            }
            Cmd::OpenTask(id) => {
                self.view = View::List;
                self.filter = Filter::All;
                self.tag_filter = None;
                self.only_fav = false;
                self.search.clear();
                self.selected = Some(id);
                self.picked.clear();
                self.picked.insert(id);
                self.kbd_scroll = true;
                self.info_task = Some(id);
            }
        }
    }

    pub fn palette_window(&mut self, ctx: &egui::Context, p: &Pal) {
        let Some(mut st) = self.palette.take() else { return };
        let entries = self.palette_entries();
        let mut scored: Vec<(i32, usize)> = entries
            .iter()
            .enumerate()
            .filter_map(|(i, e)| {
                // Downloads only appear once something is typed, so the list starts with actions.
                if e.section == "Downloads" && st.query.trim().is_empty() {
                    return None;
                }
                fuzzy_score(&st.query, &e.label).map(|s| (s, i))
            })
            .collect();
        if !st.query.trim().is_empty() {
            scored.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        }
        scored.truncate(9);
        if st.sel >= scored.len() {
            st.sel = scored.len().saturating_sub(1);
        }
        let (up, down, enter, esc) =
            ctx.input(|i| (i.key_pressed(Key::ArrowUp), i.key_pressed(Key::ArrowDown), i.key_pressed(Key::Enter), i.key_pressed(Key::Escape)));
        if down && !scored.is_empty() {
            st.sel = (st.sel + 1) % scored.len();
        }
        if up && !scored.is_empty() {
            st.sel = (st.sel + scored.len() - 1) % scored.len();
        }
        let mut chosen: Option<Cmd> = None;
        let mut close = esc;

        let screen = ctx.content_rect();
        // Dim everything behind; a click outside closes the palette.
        egui::Area::new(Id::NULL.with("palette_dim")).fixed_pos(screen.min).order(egui::Order::Foreground).show(ctx, |ui| {
            let r = ui.allocate_rect(screen, Sense::click());
            ui.painter().rect_filled(screen, 0.0, Color32::from_black_alpha(70));
            if r.clicked() {
                close = true;
            }
        });
        let w = (screen.width() - 40.0).min(560.0);
        egui::Area::new(Id::NULL.with("palette"))
            .order(egui::Order::Tooltip)
            .fixed_pos(pos2(screen.center().x - w / 2.0, screen.top() + 64.0))
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(p.card)
                    .stroke(Stroke::new(1.0, p.border))
                    .corner_radius(12.0)
                    .shadow(egui::epaint::Shadow { offset: [0, 10], blur: 30, spread: 0, color: Color32::from_black_alpha(60) })
                    .inner_margin(egui::Margin::same(8))
                    .show(ui, |ui| {
                        ui.set_width(w - 16.0);
                        let te = egui::TextEdit::singleline(&mut st.query)
                            .hint_text("Type a command, a view or a download…")
                            .font(FontId::proportional(15.0))
                            .frame(egui::Frame::NONE)
                            .desired_width(f32::INFINITY)
                            .margin(egui::Margin::symmetric(8, 8));
                        let r = ui.add(te);
                        if !st.focused {
                            r.request_focus();
                            st.focused = true;
                        }
                        if r.changed() {
                            st.sel = 0;
                        }
                        ui.painter().line_segment(
                            [pos2(r.rect.left(), r.rect.bottom() + 2.0), pos2(r.rect.right(), r.rect.bottom() + 2.0)],
                            Stroke::new(1.0, p.border),
                        );
                        ui.add_space(6.0);
                        if scored.is_empty() {
                            ui.add_space(6.0);
                            ui.label(egui::RichText::new("Nothing matches. Try fewer letters.").color(p.sub));
                            ui.add_space(6.0);
                        }
                        let mut last_section = "";
                        for (row, (_, idx)) in scored.iter().enumerate() {
                            let e = &entries[*idx];
                            if e.section != last_section && st.query.trim().is_empty() {
                                ui.add_space(2.0);
                                ui.label(egui::RichText::new(e.section.to_uppercase()).size(10.5).color(p.sub));
                                last_section = e.section;
                            }
                            let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::click());
                            let active = row == st.sel;
                            if active {
                                ui.painter().rect_filled(rect, 6.0, p.accent.gamma_multiply(0.14));
                                ui.painter().rect_stroke(rect, 6.0, Stroke::new(1.0, p.accent.gamma_multiply(0.4)), StrokeKind::Inside);
                            } else if resp.hovered() {
                                ui.painter().rect_filled(rect, 6.0, p.border.gamma_multiply(0.5));
                            }
                            let label = crate::ui::elide(ui, &e.label, FontId::proportional(13.5), p.text, rect.width() - 150.0);
                            let lh = label.size().y;
                            ui.painter().galley(pos2(rect.left() + 10.0, rect.center().y - lh / 2.0), label, p.text);
                            let right = if e.keys.is_empty() { e.section } else { e.keys };
                            ui.painter().text(pos2(rect.right() - 10.0, rect.center().y), Align2::RIGHT_CENTER, right, FontId::proportional(11.5), p.sub);
                            if resp.hovered() && ui.input(|i| i.pointer.delta() != egui::Vec2::ZERO) {
                                st.sel = row;
                            }
                            if resp.clicked() {
                                chosen = Some(e.cmd.clone());
                            }
                        }
                        ui.add_space(4.0);
                        ui.label(egui::RichText::new("↑↓ to move · Return to run · Esc to close").size(11.0).color(p.sub));
                    });
            });
        if enter && chosen.is_none() {
            if let Some((_, idx)) = scored.get(st.sel) {
                chosen = Some(entries[*idx].cmd.clone());
            }
        }
        if let Some(cmd) = chosen {
            self.run_cmd(ctx, cmd);
            return;
        }
        if !close {
            self.palette = Some(st);
        }
    }
}
