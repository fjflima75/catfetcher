//! "Grab links from a web page": load a page, list every file it links to, sorted by type,
//! and let the person tick the ones to download (or all of them).

use crate::app::*;
use crate::model::*;
use crate::ui::Pal;
use egui::{pos2, vec2, Align, Align2, Color32, FontId, Layout, Rect, RichText, Sense, Stroke, StrokeKind};
use std::collections::HashSet;
use std::sync::mpsc::{channel, Receiver};
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Kind {
    Video,
    Audio,
    Image,
    Archive,
    Document,
    Page,
}

impl Kind {
    pub const ALL: [Kind; 6] = [Kind::Video, Kind::Audio, Kind::Image, Kind::Archive, Kind::Document, Kind::Page];
    pub fn label(self) -> &'static str {
        match self {
            Kind::Video => "Video",
            Kind::Audio => "Music",
            Kind::Image => "Pictures",
            Kind::Archive => "Archives & apps",
            Kind::Document => "Documents",
            Kind::Page => "Pages & other",
        }
    }
    pub fn color(self) -> Color32 {
        match self {
            Kind::Video => Color32::from_rgb(132, 70, 200),
            Kind::Audio => Color32::from_rgb(196, 44, 98),
            Kind::Image => Color32::from_rgb(18, 124, 72),
            Kind::Archive => Color32::from_rgb(20, 108, 196),
            Kind::Document => Color32::from_rgb(168, 96, 0),
            Kind::Page => Color32::from_rgb(96, 106, 120),
        }
    }
}

pub fn kind_of(ext: &str) -> Kind {
    match ext {
        "mp4" | "m4v" | "mkv" | "mov" | "avi" | "webm" | "wmv" | "flv" | "mpg" | "mpeg" | "3gp" | "ogv" | "ts" | "m3u8" | "vob" | "divx" => Kind::Video,
        "mp3" | "m4a" | "aac" | "flac" | "wav" | "ogg" | "oga" | "opus" | "wma" | "ape" | "aiff" | "mid" => Kind::Audio,
        "jpg" | "jpeg" | "png" | "gif" | "webp" | "bmp" | "tif" | "tiff" | "svg" | "heic" | "avif" | "ico" | "raw" => Kind::Image,
        "zip" | "rar" | "7z" | "gz" | "tgz" | "bz2" | "xz" | "tar" | "dmg" | "pkg" | "exe" | "msi" | "iso" | "apk" | "deb" | "rpm" | "app" | "jar" | "torrent" => Kind::Archive,
        "pdf" | "doc" | "docx" | "xls" | "xlsx" | "ppt" | "pptx" | "txt" | "csv" | "rtf" | "odt" | "ods" | "odp" | "epub" | "mobi" | "md" | "pages" | "numbers" | "key" | "json" | "xml" => Kind::Document,
        _ => Kind::Page,
    }
}

#[derive(Clone)]
pub struct GrabItem {
    pub url: String,
    pub name: String,
    pub ext: String,
    pub kind: Kind,
    pub text: String,
    pub host: String,
    pub checked: bool,
}

pub struct GrabState {
    pub page_url: String,
    pub loaded_url: String,
    pub loading: bool,
    pub error: String,
    pub items: Vec<GrabItem>,
    rx: Option<Receiver<Result<(String, String), String>>>,
    pub kinds_on: HashSet<Kind>,
    pub search: String,
    pub same_site: bool,
    pub started: bool,
}

impl GrabState {
    pub fn new(url: String) -> Self {
        GrabState {
            page_url: url,
            loaded_url: String::new(),
            loading: false,
            error: String::new(),
            items: Vec::new(),
            rx: None,
            kinds_on: Kind::ALL.iter().copied().filter(|k| *k != Kind::Page).collect(),
            search: String::new(),
            same_site: false,
            started: false,
        }
    }

    fn visible(&self, i: &GrabItem) -> bool {
        if !self.kinds_on.contains(&i.kind) {
            return false;
        }
        if self.same_site && host_of(&i.url) != host_of(&self.loaded_url) {
            return false;
        }
        let q = self.search.trim().to_lowercase();
        q.is_empty()
            || i.name.to_lowercase().contains(&q)
            || i.text.to_lowercase().contains(&q)
            || i.ext == q.trim_start_matches('.')
    }
}

/// Text that looks like a web page rather than a file: no file ending, or .html, .php and the like.
pub fn looks_like_page(url: &str) -> bool {
    if !url.to_ascii_lowercase().starts_with("http") {
        return false;
    }
    let path = url.split(['?', '#']).next().unwrap_or(url);
    let after = path.split_once("://").map(|x| x.1).unwrap_or(path);
    let Some((_, rest)) = after.split_once('/') else { return true };
    let last = rest.rsplit('/').next().unwrap_or("");
    match last.rsplit_once('.') {
        None => true,
        Some((_, e)) => matches!(e.to_lowercase().as_str(), "html" | "htm" | "php" | "asp" | "aspx" | "jsp" | "shtml" | "cgi"),
    }
}

pub fn host_of(url: &str) -> String {
    let after = url.split_once("://").map(|x| x.1).unwrap_or(url);
    after.split(['/', '?', '#']).next().unwrap_or("").trim_start_matches("www.").to_lowercase()
}

fn origin_of(url: &str) -> String {
    match url.split_once("://") {
        Some((scheme, rest)) => format!("{}://{}", scheme, rest.split(['/', '?', '#']).next().unwrap_or("")),
        None => String::new(),
    }
}

fn decode_entities(s: &str) -> String {
    s.replace("&amp;", "&").replace("&#38;", "&").replace("&quot;", "\"").replace("&#39;", "'").replace("&#x2F;", "/").replace("&#47;", "/")
}

/// Turn a link written on a page into a full address.
pub fn resolve(base: &str, raw: &str) -> Option<String> {
    let r = decode_entities(raw.trim());
    let lower = r.to_lowercase();
    if r.is_empty()
        || r.starts_with('#')
        || ["javascript:", "mailto:", "tel:", "data:", "blob:", "about:"].iter().any(|p| lower.starts_with(p))
    {
        return None;
    }
    if lower.starts_with("magnet:") {
        return Some(r);
    }
    let full = if lower.starts_with("http://") || lower.starts_with("https://") {
        r
    } else if let Some(rest) = r.strip_prefix("//") {
        let scheme = base.split("://").next().unwrap_or("https");
        format!("{}://{}", scheme, rest)
    } else if r.starts_with('/') {
        format!("{}{}", origin_of(base), r)
    } else if lower.contains("://") {
        return None;
    } else {
        let no_q = base.split(['?', '#']).next().unwrap_or(base);
        let origin = origin_of(no_q);
        let dir = if no_q.len() > origin.len() { &no_q[..no_q.rfind('/').unwrap_or(no_q.len()) + 1] } else { "" };
        let dir = if dir.len() <= origin.len() { format!("{}/", origin) } else { dir.to_string() };
        format!("{}{}", dir, r)
    };
    let full = full.split('#').next().unwrap_or(&full).to_string();
    Some(normalize_dots(&full))
}

fn normalize_dots(url: &str) -> String {
    let Some((scheme, rest)) = url.split_once("://") else { return url.to_string() };
    let (path_part, query) = match rest.find('?') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, ""),
    };
    let mut parts: Vec<&str> = Vec::new();
    for (i, seg) in path_part.split('/').enumerate() {
        if i == 0 {
            parts.push(seg);
            continue;
        }
        match seg {
            "." => {}
            ".." => {
                if parts.len() > 1 {
                    parts.pop();
                }
            }
            s => parts.push(s),
        }
    }
    format!("{}://{}{}", scheme, parts.join("/"), query)
}

fn attr_values<'a>(tag: &'a str, names: &[&str]) -> Vec<&'a str> {
    let lower = tag.to_ascii_lowercase();
    let mut out = Vec::new();
    for name in names {
        let pat = format!("{}=", name);
        let mut from = 0;
        while let Some(i) = lower[from..].find(&pat) {
            let at = from + i;
            from = at + pat.len();
            // Must start an attribute (space before it).
            if at > 0 && !lower.as_bytes()[at - 1].is_ascii_whitespace() {
                continue;
            }
            let rest = &tag[from..];
            let v = match rest.chars().next() {
                Some(q @ ('"' | '\'')) => rest[1..].split(q).next().unwrap_or(""),
                _ => rest.split(|c: char| c.is_whitespace() || c == '>').next().unwrap_or(""),
            };
            out.push(v);
        }
    }
    out
}

fn strip_tags(s: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    for c in s.chars() {
        match c {
            '<' => inside = true,
            '>' => inside = false,
            _ if !inside => out.push(c),
            _ => {}
        }
    }
    decode_entities(out.split_whitespace().collect::<Vec<_>>().join(" ").trim())
}

/// Every link on a page, with the text shown for it when there is some.
pub fn parse_links(page_url: &str, html: &str) -> Vec<GrabItem> {
    let mut base = page_url.to_string();
    let lower = html.to_ascii_lowercase();
    if let Some(i) = lower.find("<base ") {
        let end = lower[i..].find('>').map(|e| i + e).unwrap_or(html.len());
        if let Some(v) = attr_values(&html[i..end], &["href"]).first() {
            if let Some(b) = resolve(page_url, v) {
                base = b;
            }
        }
    }
    let mut seen: HashSet<String> = HashSet::new();
    let mut items = Vec::new();
    let mut push = |url: String, text: String, items: &mut Vec<GrabItem>| {
        if url == page_url || !seen.insert(url.clone()) {
            return;
        }
        let name = name_from_url(&url);
        let path = url.split(['?', '#']).next().unwrap_or(&url);
        let last = path.rsplit('/').next().unwrap_or("");
        let ext = last.rsplit_once('.').map(|x| x.1.to_lowercase()).filter(|e| e.len() <= 5 && e.chars().all(|c| c.is_ascii_alphanumeric())).unwrap_or_default();
        let magnet = url.starts_with("magnet:");
        let ext = if magnet { "torrent".to_string() } else { ext };
        let kind = kind_of(&ext);
        items.push(GrabItem { host: if magnet { "magnet link".into() } else { host_of(&url) }, url, name, ext, kind, text, checked: kind != Kind::Page });
    };
    let mut pos = 0;
    while let Some(i) = lower[pos..].find('<') {
        let start = pos + i;
        let Some(e) = lower[start..].find('>') else { break };
        let end = start + e;
        let tag = &html[start..=end];
        let tag_lower = &lower[start..=end];
        pos = end + 1;
        if tag_lower.starts_with("<!--") || tag_lower.starts_with("</") {
            continue;
        }
        let mut text = String::new();
        if tag_lower.starts_with("<a ") {
            if let Some(close) = lower[pos..].find("</a") {
                text = strip_tags(&html[pos..pos + close]);
                if text.chars().count() > 120 {
                    text = text.chars().take(120).collect::<String>() + "…";
                }
            }
        }
        if text.is_empty() {
            if let Some(alt) = attr_values(tag, &["alt", "title"]).first() {
                text = decode_entities(alt);
            }
        }
        for v in attr_values(tag, &["href", "src", "data-src", "data-href", "data-url", "data-download", "poster"]) {
            if let Some(u) = resolve(&base, v) {
                push(u, text.clone(), &mut items);
            }
        }
        for v in attr_values(tag, &["srcset", "data-srcset"]) {
            for part in v.split(',') {
                if let Some(u) = part.split_whitespace().next().and_then(|s| resolve(&base, s)) {
                    push(u, text.clone(), &mut items);
                }
            }
        }
        if tag_lower.starts_with("<meta ") {
            for v in attr_values(tag, &["content"]) {
                let vl = v.to_ascii_lowercase();
                if vl.starts_with("http") || vl.starts_with('/') {
                    if let Some(u) = resolve(&base, v) {
                        if kind_of(&u.rsplit('.').next().unwrap_or("").to_lowercase()) != Kind::Page {
                            push(u, String::new(), &mut items);
                        }
                    }
                }
            }
        }
    }
    // Plain addresses written in the page's text or scripts that point at files.
    for u in extract_links(&decode_entities(html)) {
        let u = u.trim_end_matches(['\\', '/']).replace("\\/", "/");
        let ext = u.split(['?', '#']).next().unwrap_or("").rsplit('.').next().unwrap_or("").to_lowercase();
        if kind_of(&ext) != Kind::Page {
            push(u, String::new(), &mut items);
        }
    }
    items
}

fn fetch(url: String, ua: String) -> Result<(String, String), String> {
    use ureq::ResponseExt;
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(30)))
        .max_redirects(10)
        .user_agent(ua.as_str())
        .http_status_as_error(false)
        .build()
        .into();
    let mut resp = agent
        .get(&url)
        .header("Accept", "text/html,application/xhtml+xml,*/*;q=0.8")
        .call()
        .map_err(|e| format!("Could not reach the page: {}", e))?;
    let code = resp.status().as_u16();
    if code >= 400 {
        return Err(format!("The website answered with error {}.", code));
    }
    let final_url = resp.get_uri().to_string();
    let bytes = resp
        .body_mut()
        .with_config()
        .limit(12 * 1024 * 1024)
        .read_to_vec()
        .map_err(|e| format!("Could not read the page: {}", e))?;
    Ok((final_url, String::from_utf8_lossy(&bytes).into_owned()))
}

impl App {
    pub fn open_grab(&mut self, url: &str) {
        let mut g = GrabState::new(url.trim().to_string());
        if !g.page_url.is_empty() {
            g.started = true;
        }
        self.grab = Some(g);
    }

    fn start_fetch(&mut self, ctx: &egui::Context) {
        let ua = USER_AGENTS[3].1.to_string(); // a browser's name, so pages answer as they do for people
        let Some(g) = self.grab.as_mut() else { return };
        let mut url = g.page_url.trim().to_string();
        if url.is_empty() {
            g.error = "Type or paste the address of a web page first.".into();
            return;
        }
        if !url.to_lowercase().starts_with("http://") && !url.to_lowercase().starts_with("https://") {
            url = format!("https://{}", url);
            g.page_url = url.clone();
        }
        let (tx, rx) = channel();
        g.rx = Some(rx);
        g.loading = true;
        g.error.clear();
        g.items.clear();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(fetch(url, ua));
            ctx.request_repaint();
        });
    }

    pub fn grab_window(&mut self, ctx: &egui::Context, p: &Pal) {
        if self.grab.is_none() {
            return;
        }
        // Pick up a finished page load.
        if let Some(g) = self.grab.as_mut() {
            if let Some(rx) = &g.rx {
                if let Ok(res) = rx.try_recv() {
                    g.loading = false;
                    g.rx = None;
                    match res {
                        Ok((final_url, html)) => {
                            g.loaded_url = final_url.clone();
                            g.items = parse_links(&final_url, &html);
                            if g.items.is_empty() {
                                g.error = "No links were found on this page. Some sites build their pages with scripts; try the address of the page that lists the files.".into();
                            } else if !g.items.iter().any(|i| i.kind != Kind::Page) {
                                g.kinds_on.insert(Kind::Page);
                            }
                        }
                        Err(e) => g.error = e,
                    }
                }
            }
            if g.loading {
                ctx.request_repaint_after(Duration::from_millis(100));
            }
        }
        if self.grab.as_ref().map(|g| g.started && !g.loading && g.items.is_empty() && g.error.is_empty() && g.rx.is_none()).unwrap_or(false) {
            if let Some(g) = self.grab.as_mut() {
                g.started = false;
            }
            self.start_fetch(ctx);
        }

        let mut open = true;
        let mut do_fetch = false;
        let mut download: Option<Vec<(String, String)>> = None;
        let mut close = false;
        let folder = self.st.settings.download_folder.clone();
        let reduce_motion = self.st.settings.reduce_motion;
        let g = self.grab.as_mut().unwrap();
        egui::Window::new("Grab Links from a Web Page")
            .id(egui::Id::NULL.with("grab_window"))
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .default_size(vec2(640.0, (ctx.content_rect().height() - 40.0).clamp(360.0, 640.0)))
            .max_height(ctx.content_rect().height() - 20.0)
            .min_size(vec2(520.0, 380.0))
            .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
            .show(ctx, |ui| {
                // 1. The page.
                ui.horizontal(|ui| {
                    let r = ui.add(
                        egui::TextEdit::singleline(&mut g.page_url)
                            .hint_text("Web page address, e.g. https://example.com/downloads")
                            .desired_width(ui.available_width() - 110.0),
                    );
                    if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        do_fetch = true;
                    }
                    let label = if g.items.is_empty() { "Find Links" } else { "Reload" };
                    if ui.add_enabled(!g.loading, egui::Button::new(RichText::new(label).color(Color32::WHITE)).fill(p.button).min_size(vec2(96.0, 24.0))).clicked() {
                        do_fetch = true;
                    }
                });
                if g.loading {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(RichText::new("Reading the page…").color(p.sub));
                    });
                    // Placeholder rows where the links will appear.
                    for i in 0..6 {
                        let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::hover());
                        crate::ui::skeleton(ui, Rect::from_center_size(pos2(row.left() + 14.0, row.center().y), vec2(15.0, 15.0)), p, reduce_motion);
                        crate::ui::skeleton(ui, Rect::from_min_size(pos2(row.left() + 30.0, row.center().y - 9.0), vec2(42.0, 18.0)), p, reduce_motion);
                        let w = (row.width() - 90.0) * (0.45 + 0.08 * (i % 4) as f32);
                        crate::ui::skeleton(ui, Rect::from_min_size(pos2(row.left() + 82.0, row.top() + 5.0), vec2(w, 10.0)), p, reduce_motion);
                        crate::ui::skeleton(ui, Rect::from_min_size(pos2(row.left() + 82.0, row.top() + 21.0), vec2(w * 0.5, 8.0)), p, reduce_motion);
                    }
                }
                if !g.error.is_empty() {
                    ui.colored_label(p.danger, &g.error);
                }
                if g.items.is_empty() {
                    if !g.loading && g.error.is_empty() {
                        ui.add_space(30.0);
                        ui.vertical_centered(|ui| {
                            ui.label(RichText::new("Paste the address of any web page and press Find Links.").size(14.0).color(p.sub));
                            ui.label(RichText::new("Every file it links to is listed by type, so you can pick some or all of them.").color(p.sub));
                        });
                    }
                    return;
                }
                ui.add_space(4.0);

                // 2. Types to show.
                ui.horizontal_wrapped(|ui| {
                    for k in Kind::ALL {
                        let n = g.items.iter().filter(|i| i.kind == k).count();
                        if n == 0 {
                            continue;
                        }
                        let on = g.kinds_on.contains(&k);
                        let text = RichText::new(format!("{}  {}", k.label(), n)).color(if on { Color32::WHITE } else { p.text });
                        let b = egui::Button::new(text).fill(if on { k.color() } else { p.card }).stroke(Stroke::new(1.0, if on { k.color() } else { p.border })).corner_radius(12.0);
                        if ui.add(b).on_hover_text(if on { "Hide this type" } else { "Show this type" }).clicked() {
                            if on {
                                g.kinds_on.remove(&k);
                            } else {
                                g.kinds_on.insert(k);
                            }
                        }
                    }
                });
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut g.search).hint_text("Filter by name, text or ending (mp3, zip…)").desired_width(260.0));
                    ui.checkbox(&mut g.same_site, "Only this website");
                });
                ui.separator();

                // 3. The list.
                let visible: Vec<usize> = (0..g.items.len()).filter(|i| g.visible(&g.items[*i])).collect();
                let chosen = visible.iter().filter(|i| g.items[**i].checked).count();
                ui.horizontal(|ui| {
                    let mut all = chosen == visible.len() && !visible.is_empty();
                    if ui.checkbox(&mut all, "").on_hover_text("Select all shown").changed() {
                        for i in &visible {
                            g.items[*i].checked = all;
                        }
                    }
                    ui.label(RichText::new(format!("{} of {} shown selected", chosen, visible.len())).strong());
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.small_button("Invert").clicked() {
                            for i in &visible {
                                g.items[*i].checked = !g.items[*i].checked;
                            }
                        }
                        if ui.small_button("None").clicked() {
                            for i in &visible {
                                g.items[*i].checked = false;
                            }
                        }
                        if ui.small_button("All").clicked() {
                            for i in &visible {
                                g.items[*i].checked = true;
                            }
                        }
                    });
                });
                let list_h = (ui.available_height() - 46.0).max(120.0);
                egui::ScrollArea::vertical().max_height(list_h).auto_shrink([false, false]).show_rows(ui, 36.0, visible.len(), |ui, range| {
                    for idx in range {
                        let item = &mut g.items[visible[idx]];
                        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::click());
                        let hovered = resp.hovered();
                        if item.checked {
                            ui.painter().rect_filled(rect, 5.0, p.accent.gamma_multiply(0.10));
                        } else if hovered {
                            ui.painter().rect_filled(rect, 5.0, p.border.gamma_multiply(0.5));
                        }
                        // Checkbox.
                        let cb = Rect::from_center_size(pos2(rect.left() + 14.0, rect.center().y), vec2(15.0, 15.0));
                        if item.checked {
                            ui.painter().rect_filled(cb, 4.0, p.accent);
                            let s = Stroke::new(1.8, Color32::WHITE);
                            ui.painter().line_segment([cb.center() + vec2(-3.8, 0.2), cb.center() + vec2(-1.0, 3.0)], s);
                            ui.painter().line_segment([cb.center() + vec2(-1.0, 3.0), cb.center() + vec2(4.0, -3.2)], s);
                        } else {
                            ui.painter().rect(cb, 4.0, p.card, Stroke::new(1.2, p.field_border), StrokeKind::Inside);
                        }
                        // Type badge.
                        let badge = Rect::from_min_size(pos2(rect.left() + 30.0, rect.center().y - 9.0), vec2(42.0, 18.0));
                        ui.painter().rect_filled(badge, 4.0, item.kind.color());
                        let ext = if item.ext.is_empty() { "PAGE".to_string() } else { item.ext.to_uppercase().chars().take(5).collect() };
                        ui.painter().text(badge.center(), Align2::CENTER_CENTER, ext, FontId::proportional(9.5), Color32::WHITE);
                        // Name and where it comes from.
                        let tx = rect.left() + 82.0;
                        let w = rect.right() - tx - 8.0;
                        let name = crate::ui::elide(ui, &item.name, FontId::proportional(13.0), p.text, w);
                        ui.painter().galley(pos2(tx, rect.top() + 2.0), name, p.text);
                        let second = if item.text.is_empty() || item.text == item.name { item.host.clone() } else { format!("{}  ·  {}", item.text, item.host) };
                        let sub = crate::ui::elide(ui, &second, FontId::proportional(11.0), p.sub, w);
                        ui.painter().galley(pos2(tx, rect.top() + 19.0), sub, p.sub);
                        if resp.clicked() {
                            item.checked = !item.checked;
                        }
                        resp.on_hover_text(item.url.clone());
                    }
                });
                ui.separator();

                // 4. Download.
                ui.horizontal(|ui| {
                    ui.label(RichText::new(format!("Saves to {}", folder)).small().color(p.sub));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let label = if chosen == 1 { "Download 1 File".to_string() } else { format!("Download {} Files", chosen) };
                        let b = egui::Button::new(RichText::new(label).color(Color32::WHITE)).fill(p.button).min_size(vec2(150.0, 28.0));
                        if ui.add_enabled(chosen > 0, b).clicked() {
                            let page = if g.loaded_url.is_empty() { g.page_url.clone() } else { g.loaded_url.clone() };
                            download = Some(visible.iter().filter(|i| g.items[**i].checked).map(|i| (g.items[*i].url.clone(), page.clone())).collect());
                        }
                        if ui.add(egui::Button::new("Cancel").min_size(vec2(80.0, 28.0))).clicked() {
                            close = true;
                        }
                    });
                });
            });
        if do_fetch {
            self.start_fetch(ctx);
        }
        if let Some(list) = download {
            let n = list.len();
            let referer = list.first().map(|x| x.1.clone()).unwrap_or_default();
            let mut f = self.blank_form(list.into_iter().map(|x| x.0).collect::<Vec<_>>().join("\n"));
            // Many sites only hand out files to visitors coming from their own page.
            f.referer = referer;
            self.apply_form(f);
            self.note(format!("Added {} download{}", n, if n == 1 { "" } else { "s" }));
            close = true;
        }
        if !open || close {
            self.grab = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_and_sorts_links() {
        let html = r##"<html><head><base href="https://ex.com/files/"></head><body>
            <a href="song.mp3">My Song</a>
            <a href='/videos/clip.mp4?x=1&amp;y=2'>Clip</a>
            <a href="../docs/manual.pdf">Manual <b>PDF</b></a>
            <img src="//cdn.ex.com/pic.jpg" alt="Photo">
            <a href="https://other.org/app.dmg">App</a>
            <a href="magnet:?xt=urn:btih:cab507494d02ebb1178b38f2e9d7be299c86b862&amp;dn=Big">Torrent</a><a href="about.html">About</a>
            <a href="javascript:void(0)">x</a> <a href="#top">top</a>
            <script>var u = "https://ex.com/extra/pack.zip";</script>
        </body></html>"##;
        let items = parse_links("https://ex.com/files/index.html", html);
        let urls: Vec<&str> = items.iter().map(|i| i.url.as_str()).collect();
        assert!(urls.contains(&"https://ex.com/files/song.mp3"));
        assert!(urls.contains(&"https://ex.com/videos/clip.mp4?x=1&y=2"));
        assert!(urls.contains(&"https://ex.com/docs/manual.pdf"));
        assert!(urls.contains(&"https://cdn.ex.com/pic.jpg"));
        assert!(urls.contains(&"https://other.org/app.dmg"));
        assert!(urls.contains(&"https://ex.com/files/about.html"));
        assert!(urls.contains(&"https://ex.com/extra/pack.zip"));
        assert!(!urls.iter().any(|u| u.contains("javascript") || u.ends_with("#top")));
        let mag = items.iter().find(|i| i.url.starts_with("magnet:")).unwrap();
        assert!(mag.ext == "torrent" && mag.kind == Kind::Archive && mag.url.ends_with("&dn=Big"));
        let song = items.iter().find(|i| i.ext == "mp3").unwrap();
        assert_eq!(song.kind, Kind::Audio);
        assert_eq!(song.text, "My Song");
        assert_eq!(items.iter().find(|i| i.ext == "pdf").unwrap().text, "Manual PDF");
        assert_eq!(items.iter().find(|i| i.ext == "html").unwrap().kind, Kind::Page);
        assert!(!items.iter().find(|i| i.ext == "html").unwrap().checked);
    }

    #[test]
    fn page_or_file() {
        assert!(looks_like_page("https://ex.com"));
        assert!(looks_like_page("https://ex.com/downloads/"));
        assert!(looks_like_page("https://ex.com/list.php?id=3"));
        assert!(!looks_like_page("https://ex.com/a/file.zip"));
    }
}
