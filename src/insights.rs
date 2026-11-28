//! Insights: totals, files per day, space by type and top websites, from the real download list.

use crate::app::*;
use crate::features::{bytes_by_type, finished_per_day, top_hosts};
use crate::model::*;
use crate::ui::*;
use egui::{pos2, vec2, Align2, FontId, Rect, RichText, Sense, Stroke, StrokeKind, Ui};

fn card(ui: &mut Ui, p: &Pal, add: impl FnOnce(&mut Ui)) {
    egui::Frame::new()
        .fill(p.card)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(tokens::RADIUS_LG)
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.vertical(add);
        });
}

impl App {
    pub fn insights_view(&mut self, ui: &mut Ui, p: &Pal) {
        let (hrect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 36.0), Sense::hover());
        ui.painter().text(pos2(hrect.left() + 2.0, hrect.center().y), Align2::LEFT_CENTER, "Insights", FontId::proportional(15.5), p.text);
        let tasks = self.st.tasks.clone();
        let finished: Vec<&Task> = tasks.iter().filter(|t| t.status == Status::Finished).collect();
        let failed = tasks.iter().filter(|t| t.status == Status::Failed).count();

        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            // 1. Headline numbers.
            let speeds: Vec<f64> = finished.iter().filter(|t| t.avg_speed > 0.0).map(|t| t.avg_speed).collect();
            let avg = if speeds.is_empty() { None } else { Some(speeds.iter().sum::<f64>() / speeds.len() as f64) };
            let rate = if finished.len() + failed == 0 { None } else { Some(finished.len() as f64 / (finished.len() + failed) as f64 * 100.0) };
            let tiles: [(&str, String, String); 4] = [
                ("Downloaded", fmt_bytes(self.st.settings.total_downloaded_ever), "since you started".into()),
                ("Files finished", self.st.settings.files_finished_ever.to_string(), format!("{} in the list now", finished.len())),
                ("Average speed", avg.map(fmt_speed).unwrap_or_else(|| "—".into()), "of finished files".into()),
                ("Success rate", rate.map(|r| format!("{:.0}%", r)).unwrap_or_else(|| "—".into()), format!("{} failed", failed)),
            ];
            // Equal-width tiles: four across on wide windows, two on narrow ones.
            let gap = 10.0;
            let cols = if ui.available_width() > 640.0 { 4 } else { 2 };
            let w = (ui.available_width() - gap * (cols as f32 - 1.0)) / cols as f32;
            for row in tiles.chunks(cols) {
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for (label, value, note) in row {
                        ui.allocate_ui_with_layout(vec2(w, 84.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                            ui.set_width(w);
                            card(ui, p, |ui| {
                                ui.label(RichText::new(*label).size(tokens::TEXT_SMALL).color(p.sub));
                                ui.label(RichText::new(value).size(tokens::TEXT_H1).strong().color(p.text));
                                ui.label(RichText::new(note).size(tokens::TEXT_CAPTION).color(p.sub));
                            });
                        });
                    }
                });
                ui.add_space(gap);
            }

            if finished.is_empty() {
                card(ui, p, |ui| {
                    ui.add_space(8.0);
                    ui.vertical_centered(|ui| {
                        paint_glyph(ui, Rect::from_center_size(ui.cursor().center_top() + vec2(0.0, 10.0), vec2(22.0, 22.0)), Glyph::Chart, p.sub);
                        ui.add_space(26.0);
                        ui.label(RichText::new("Charts appear after your first finished download").color(p.text));
                        ui.label(RichText::new("Files per day, space by type and your top websites.").size(tokens::TEXT_SMALL).color(p.sub));
                    });
                    ui.add_space(8.0);
                });
                return;
            }

            // 2. Files per day, last 14 days (hover a bar for the exact numbers).
            card(ui, p, |ui| {
                section_label(ui, "Finished per day · last 14 days", p);
                let days = finished_per_day(&tasks, 14, chrono::Local::now());
                let max = days.iter().map(|d| d.1).max().unwrap_or(0).max(1);
                let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 120.0), Sense::hover());
                let bw = rect.width() / days.len() as f32;
                for (i, (label, files, bytes)) in days.iter().enumerate() {
                    let h = (*files as f32 / max as f32) * (rect.height() - 22.0);
                    let x0 = rect.left() + i as f32 * bw + bw * 0.18;
                    let bar = Rect::from_min_max(pos2(x0, rect.bottom() - 16.0 - h.max(2.0)), pos2(x0 + bw * 0.64, rect.bottom() - 16.0));
                    let column = Rect::from_min_max(pos2(rect.left() + i as f32 * bw, rect.top()), pos2(rect.left() + (i + 1) as f32 * bw, rect.bottom()));
                    let tip = format!("{} — {} file{}, {}", label, files, if *files == 1 { "" } else { "s" }, fmt_bytes(*bytes));
                    let resp = ui.interact(column, egui::Id::NULL.with(("day", i)), Sense::hover());
                    let col = if *files == 0 { p.track } else if resp.hovered() { p.accent_text } else { p.accent };
                    ui.painter().rect_filled(bar, tokens::RADIUS_SM, col);
                    if i % 2 == 1 || days.len() <= 7 {
                        ui.painter().text(pos2(bar.center().x, rect.bottom() - 6.0), Align2::CENTER_CENTER, label.split(' ').next().unwrap_or(""), FontId::proportional(10.0), p.sub);
                    }
                    a11y(&resp, &tip);
                    resp.on_hover_text(tip);
                }
            });
            ui.add_space(10.0);

            // 3. Space by type and top websites, side by side when there's room.
            let types = bytes_by_type(&tasks);
            let hosts = top_hosts(&tasks, 5);
            let total: u64 = types.iter().map(|t| t.1).sum::<u64>().max(1);
            let two = ui.available_width() > 560.0;
            let draw_types = |ui: &mut Ui| {
                card(ui, p, |ui| {
                    section_label(ui, "Space by type", p);
                    for (k, bytes, n) in &types {
                        let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::hover());
                        ui.painter().text(pos2(row.left(), row.top() + 8.0), Align2::LEFT_CENTER, k.label(), FontId::proportional(tokens::TEXT_BODY), p.text);
                        ui.painter().text(
                            pos2(row.right(), row.top() + 8.0),
                            Align2::RIGHT_CENTER,
                            format!("{} · {} file{}", fmt_bytes(*bytes), n, if *n == 1 { "" } else { "s" }),
                            FontId::proportional(tokens::TEXT_SMALL),
                            p.sub,
                        );
                        let track = Rect::from_min_max(pos2(row.left(), row.bottom() - 9.0), pos2(row.right(), row.bottom() - 4.0));
                        ui.painter().rect_filled(track, 2.5, p.track);
                        let fill = Rect::from_min_max(track.min, pos2(track.left() + track.width() * (*bytes as f32 / total as f32), track.bottom()));
                        ui.painter().rect_filled(fill, 2.5, k.color());
                    }
                });
            };
            let draw_hosts = |ui: &mut Ui| {
                card(ui, p, |ui| {
                    section_label(ui, "Top websites", p);
                    for (h, n) in &hosts {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(h).color(p.text));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(RichText::new(format!("{} download{}", n, if *n == 1 { "" } else { "s" })).size(tokens::TEXT_SMALL).color(p.sub));
                            });
                        });
                    }
                });
            };
            if two {
                ui.columns(2, |cols| {
                    draw_types(&mut cols[0]);
                    draw_hosts(&mut cols[1]);
                });
            } else {
                draw_types(ui);
                ui.add_space(10.0);
                draw_hosts(ui);
            }
            let _ = StrokeKind::Inside;
        });
    }
}
