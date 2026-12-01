//! Sidebar navigation (views, library, saved views, tags) and the recent-activity popover.

use crate::app::*;
use crate::features::View;
use crate::model::*;
use crate::ui::*;
use egui::{pos2, vec2, Align2, Color32, FontId, Id, Key, Rect, RichText, Sense, Stroke, Ui};

impl App {
    /// One navigation row: icon, label, count. Returns its response.
    #[allow(clippy::too_many_arguments)]
    fn nav_item(&mut self, ui: &mut Ui, id: Id, glyph: Option<Glyph>, dot: Option<Color32>, label: &str, count: Option<usize>, selected: bool, p: &Pal) -> egui::Response {
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), tokens::NAV_ITEM_H), Sense::click());
        let resp = ui.interact(rect, id, Sense::click()).union(resp);
        if selected {
            ui.painter().rect_filled(rect, tokens::RADIUS_MD, p.accent.gamma_multiply(if p.dark { 0.22 } else { 0.12 }));
        } else if resp.hovered() {
            ui.painter().rect_filled(rect, tokens::RADIUS_MD, p.hover);
        }
        if resp.has_focus() {
            ui.painter().rect_stroke(rect, tokens::RADIUS_MD, Stroke::new(1.5, p.accent), egui::StrokeKind::Inside);
        }
        let fg = if selected { p.accent_text } else { p.text };
        let icon_r = Rect::from_center_size(pos2(rect.left() + 14.0, rect.center().y), vec2(18.0, 18.0));
        if let Some(g) = glyph {
            paint_glyph(ui, icon_r, g, if selected { p.accent_text } else { p.sub });
        } else if let Some(c) = dot {
            ui.painter().circle_filled(icon_r.center(), 4.0, c);
        }
        let count_w = if count.is_some() { 34.0 } else { 6.0 };
        let g = elide(ui, label, FontId::proportional(tokens::TEXT_BODY + 0.5), fg, rect.width() - 30.0 - count_w);
        let gh = g.size().y;
        ui.painter().galley(pos2(rect.left() + 28.0, rect.center().y - gh / 2.0), g, fg);
        if let Some(n) = count {
            if n > 0 {
                ui.painter().text(pos2(rect.right() - 8.0, rect.center().y), Align2::RIGHT_CENTER, n.to_string(), FontId::proportional(tokens::TEXT_SMALL), p.sub);
            }
        }
        let spoken = match count {
            Some(n) => format!("{}, {}", label, n),
            None => label.to_string(),
        };
        a11y(&resp, &spoken);
        resp
    }

    pub fn sidebar(&mut self, ui: &mut Ui, p: &Pal) {
        let r = ui.max_rect();
        // Hairline on the right edge, full height.
        ui.painter().line_segment(
            [pos2(r.right() + 9.5, r.top() - 10.0), pos2(r.right() + 9.5, r.bottom() + 8.0)],
            Stroke::new(1.0, p.border),
        );
        ui.spacing_mut().item_spacing.y = 1.0;
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            let in_list = self.view == View::List;
            let plain = !self.only_fav && self.tag_filter.is_none();
            let glyphs = [Glyph::Layers, Glyph::Down, Glyph::Pause, Glyph::Clock, Glyph::Check, Glyph::Up, Glyph::Alert];
            for (f, g) in Filter::ALL.iter().zip(glyphs) {
                let n = self.st.tasks.iter().filter(|t| f.matches(t.status)).count();
                if matches!(f, Filter::Failed | Filter::Seeding) && n == 0 {
                    continue; // only shown when there is something in them
                }
                let sel = in_list && plain && self.filter == *f;
                if self.nav_item(ui, Id::NULL.with(("nav", f.label())), Some(g), None, f.label(), Some(n), sel, p).clicked() {
                    self.filter = *f;
                    self.only_fav = false;
                    self.tag_filter = None;
                    self.view = View::List;
                }
            }

            ui.add_space(12.0);
            section_label(ui, "Library", p);
            ui.add_space(2.0);
            let favs = self.st.tasks.iter().filter(|t| t.favorite).count();
            let fav_glyph = if self.only_fav { Glyph::StarFilled } else { Glyph::Star };
            if self.nav_item(ui, Id::NULL.with("nav_fav"), Some(fav_glyph), None, "Favourites", Some(favs), in_list && self.only_fav, p).clicked() {
                self.filter = Filter::All;
                self.only_fav = true;
                self.tag_filter = None;
                self.view = View::List;
            }
            if self.nav_item(ui, Id::NULL.with("nav_insights"), Some(Glyph::Chart), None, "Insights", None, self.view == View::Insights, p).clicked() {
                self.view = View::Insights;
            }

            self.saved_views_section(ui, p);
            self.tags_section(ui, p);
        });
    }

    fn saved_views_section(&mut self, ui: &mut Ui, p: &Pal) {
        let has_views = !self.st.settings.saved_views.is_empty();
        if !has_views && self.naming_view.is_none() && !self.view_is_custom() {
            return;
        }
        ui.add_space(12.0);
        section_label(ui, "Saved views", p);
        ui.add_space(2.0);
        let mut remove = None;
        let views = self.st.settings.saved_views.clone();
        for (i, v) in views.iter().enumerate() {
            let sel = self.view == View::List && self.current_view(v.name.clone()) == *v;
            let resp = self.nav_item(ui, Id::NULL.with(("view", i)), Some(Glyph::Search), None, &v.name, None, sel, p);
            if resp.clicked() {
                self.apply_saved_view(v);
            }
            resp.context_menu(|ui| {
                if ui.button("Delete View").clicked() {
                    remove = Some(i);
                    ui.close();
                }
            });
        }
        if let Some(i) = remove {
            let name = self.st.settings.saved_views.remove(i).name;
            self.mark_dirty();
            self.note(format!("Deleted view “{}”", name));
        }
        if let Some(mut name) = self.naming_view.take() {
            let r = ui.add(egui::TextEdit::singleline(&mut name).hint_text("Name this view").desired_width(f32::INFINITY));
            if !r.has_focus() && name.is_empty() && !r.lost_focus() {
                r.request_focus();
            }
            let enter = r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
            let esc = ui.input(|i| i.key_pressed(Key::Escape));
            let mut keep = true;
            if enter {
                match self.save_view(&name) {
                    Ok(()) => {
                        keep = false;
                        self.toast(crate::features::ToastKind::Success, format!("Saved view “{}”", name.trim()));
                    }
                    Err(e) => {
                        ui.colored_label(p.danger, e);
                        r.request_focus();
                    }
                }
            } else if esc || (r.lost_focus() && name.trim().is_empty()) {
                keep = false;
            } else if let Some(err) = self.view_name_problem(&name) {
                ui.label(RichText::new(err).size(tokens::TEXT_CAPTION).color(p.warning));
            }
            if keep {
                self.naming_view = Some(name);
            }
        } else if self.view_is_custom() && self.view == View::List {
            let resp = ui.add(egui::Button::new(RichText::new("+ Save current view").color(p.accent_text).size(tokens::TEXT_SMALL)).frame(false));
            if resp.on_hover_text("Keep this filter, tag and search in the sidebar").clicked() {
                self.naming_view = Some(String::new());
            }
        }
    }

    /// Inline check while typing a view name (shown before pressing Return).
    pub fn view_name_problem(&self, name: &str) -> Option<String> {
        let n = name.trim();
        if n.chars().count() > 40 {
            Some("Keep it under 40 characters".into())
        } else if !n.is_empty() && self.st.settings.saved_views.iter().any(|v| v.name.eq_ignore_ascii_case(n)) {
            Some("That name is taken".into())
        } else {
            None
        }
    }

    fn tags_section(&mut self, ui: &mut Ui, p: &Pal) {
        ui.add_space(12.0);
        section_label(ui, "Tags", p);
        ui.add_space(2.0);
        let mut defs: Vec<TagDef> = self.st.settings.tags.clone();
        defs.sort_by(|a, b| a.name.cmp(&b.name));
        let mut remove: Option<String> = None;
        for d in defs {
            let n = self.st.tasks.iter().filter(|t| t.tags.contains(&d.name)).count();
            let sel = self.view == View::List && self.tag_filter.as_deref() == Some(d.name.as_str());
            let dot = Color32::from_rgb(d.color[0], d.color[1], d.color[2]);
            let resp = self.nav_item(ui, Id::NULL.with(("tag", d.name.as_str())), None, Some(dot), &d.name, Some(n), sel, p);
            if resp.clicked() {
                self.tag_filter = if sel { None } else { Some(d.name.clone()) };
                self.view = View::List;
            }
            let name = d.name.clone();
            resp.context_menu(|ui| {
                if ui.button("Choose Folder for Tag…").clicked() {
                    if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                        if let Some(td) = self.st.settings.tags.iter_mut().find(|t| t.name == name) {
                            td.folder = dir.display().to_string();
                        }
                        self.mark_dirty();
                    }
                    ui.close();
                }
                if ui.button("Delete Tag").clicked() {
                    remove = Some(name.clone());
                    ui.close();
                }
            });
        }
        if let Some(name) = remove {
            self.st.settings.tags.retain(|t| t.name != name);
            for t in self.st.tasks.iter_mut() {
                t.tags.retain(|x| x != &name);
            }
            if self.tag_filter.as_deref() == Some(name.as_str()) {
                self.tag_filter = None;
            }
            self.mark_dirty();
            self.note(format!("Deleted tag “{}”", name));
        }
        ui.add_space(6.0);
        let r = ui.add(egui::TextEdit::singleline(&mut self.new_tag).hint_text("+ New tag").desired_width(f32::INFINITY));
        let typed = self.new_tag.trim().to_lowercase();
        let clash = !typed.is_empty() && self.st.settings.tags.iter().any(|t| t.name == typed);
        if clash {
            ui.label(RichText::new("That tag already exists").size(tokens::TEXT_CAPTION).color(p.warning));
        }
        if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) && !typed.is_empty() && !clash {
            // A colour from a small, calm set so tags stay distinguishable.
            let palette = [[46, 140, 222], [232, 82, 126], [150, 88, 214], [42, 168, 110], [230, 140, 40], [90, 110, 140]];
            let color = palette[self.st.settings.tags.len() % palette.len()];
            self.st.settings.tags.push(TagDef { name: typed, extensions: Vec::new(), folder: String::new(), color });
            self.new_tag.clear();
            self.mark_dirty();
        }
    }

    /// Recent activity, under the bell in the top bar.
    pub fn activity_popover(&mut self, ctx: &egui::Context, p: &Pal) {
        if !self.show_activity {
            return;
        }
        let screen = ctx.content_rect();
        let w = 340.0_f32.min(screen.width() - 20.0);
        let mut close = false;
        let mut go: Option<u64> = None;
        let area = egui::Area::new(Id::NULL.with("activity"))
            .order(egui::Order::Foreground)
            .fixed_pos(pos2(screen.right() - w - 12.0, tokens::TOOLBAR_H + 6.0))
            .show(ctx, |ui| {
                egui::Frame::popup(ui.style()).fill(p.card).corner_radius(tokens::RADIUS_LG).inner_margin(egui::Margin::same(12)).show(ui, |ui| {
                    ui.set_width(w - 24.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Recent activity").size(tokens::TEXT_TITLE).strong());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("Clear").on_hover_text("Clear the history").clicked() {
                                self.st.activity.clear();
                                self.mark_dirty();
                            }
                        });
                    });
                    ui.add_space(4.0);
                    if self.st.activity.is_empty() {
                        ui.add_space(12.0);
                        ui.vertical_centered(|ui| {
                            ui.label(RichText::new("No activity yet").color(p.sub));
                            ui.label(RichText::new("Finished and failed downloads show up here.").size(tokens::TEXT_SMALL).color(p.sub));
                        });
                        ui.add_space(12.0);
                        return;
                    }
                    egui::ScrollArea::vertical().max_height((screen.height() - 140.0).max(160.0)).show(ui, |ui| {
                        let now = chrono::Local::now().timestamp();
                        for (i, a) in self.st.activity.iter().rev().take(80).enumerate() {
                            let (g, col, word) = match a.kind {
                                ActivityKind::Finished => (Glyph::Check, p.success, "Finished"),
                                ActivityKind::Failed => (Glyph::Alert, p.danger, "Failed"),
                                ActivityKind::Added => (Glyph::Down, p.accent_text, "Added"),
                                ActivityKind::Info => (Glyph::Info, p.sub, "Note"),
                            };
                            let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::click());
                            if resp.hovered() && a.task.is_some() {
                                ui.painter().rect_filled(rect, tokens::RADIUS_MD, p.hover);
                            }
                            paint_glyph(ui, Rect::from_center_size(pos2(rect.left() + 14.0, rect.center().y), vec2(18.0, 18.0)), g, col);
                            let t = elide(ui, &a.text, FontId::proportional(tokens::TEXT_BODY), p.text, rect.width() - 36.0);
                            ui.painter().galley(pos2(rect.left() + 30.0, rect.top() + 4.0), t, p.text);
                            let ago = relative_time(now - a.time);
                            ui.painter().text(pos2(rect.left() + 30.0, rect.top() + 29.0), Align2::LEFT_CENTER, format!("{} · {}", word, ago), FontId::proportional(tokens::TEXT_CAPTION), p.sub);
                            a11y(&resp, &format!("{}: {}", word, a.text));
                            if resp.clicked() {
                                go = a.task;
                            }
                            let _ = i;
                        }
                    });
                });
            });
        // Click outside closes it (but not the bell itself, which toggles).
        if ctx.input(|i| i.pointer.any_click()) && !area.response.contains_pointer() {
            let over_bell = ctx.pointer_latest_pos().map(|pp| pp.y < tokens::TOOLBAR_H && pp.x > screen.right() - 70.0).unwrap_or(false);
            if !over_bell {
                close = true;
            }
        }
        if let Some(id) = go {
            if self.task(id).is_some() {
                self.run_cmd(ctx, crate::palette::Cmd::OpenTask(id));
                close = true;
            }
        }
        if close {
            self.show_activity = false;
        }
    }
}

pub fn relative_time(secs: i64) -> String {
    match secs {
        s if s < 60 => "just now".to_string(),
        s if s < 3600 => format!("{} min ago", s / 60),
        s if s < 86_400 => format!("{} h ago", s / 3600),
        s if s < 2 * 86_400 => "yesterday".to_string(),
        s => format!("{} days ago", s / 86_400),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn relative_times_read_naturally() {
        assert_eq!(super::relative_time(5), "just now");
        assert_eq!(super::relative_time(125), "2 min ago");
        assert_eq!(super::relative_time(7200), "2 h ago");
        assert_eq!(super::relative_time(90_000), "yesterday");
        assert_eq!(super::relative_time(3 * 86_400), "3 days ago");
    }
}
