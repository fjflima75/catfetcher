//! The CatFetcher icon: a sneaky black cat peeking over a blue download bar at night,
//! eyes narrowed and glancing sideways. Drawn from simple shapes, smoothed by sampling
//! each pixel 16 times, so it needs no picture files.

type Rgba = [f32; 4];

fn mix(dst: Rgba, src: [f32; 3], a: f32) -> Rgba {
    [dst[0] + (src[0] - dst[0]) * a, dst[1] + (src[1] - dst[1]) * a, dst[2] + (src[2] - dst[2]) * a, dst[3] + (1.0 - dst[3]) * a]
}

fn in_round_rect(x: f32, y: f32, x0: f32, y0: f32, x1: f32, y1: f32, r: f32) -> bool {
    if x < x0 || x > x1 || y < y0 || y > y1 {
        return false;
    }
    let cx = x.clamp(x0 + r, x1 - r);
    let cy = y.clamp(y0 + r, y1 - r);
    (x - cx).powi(2) + (y - cy).powi(2) <= r * r
}

fn in_ellipse(x: f32, y: f32, cx: f32, cy: f32, rx: f32, ry: f32) -> bool {
    ((x - cx) / rx).powi(2) + ((y - cy) / ry).powi(2) <= 1.0
}

fn in_triangle(x: f32, y: f32, a: (f32, f32), b: (f32, f32), c: (f32, f32)) -> bool {
    let s = |p: (f32, f32), q: (f32, f32)| (x - q.0) * (p.1 - q.1) - (p.0 - q.0) * (y - q.1);
    let d1 = s(a, b);
    let d2 = s(b, c);
    let d3 = s(c, a);
    let neg = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
    let pos = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
    !(neg && pos)
}

fn near_segment(x: f32, y: f32, a: (f32, f32), b: (f32, f32), w: f32) -> bool {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let t = (((x - a.0) * dx + (y - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    let (px, py) = (a.0 + t * dx, a.1 + t * dy);
    (x - px).powi(2) + (y - py).powi(2) <= w * w
}

/// Colour of one point of the icon (coordinates 0..1, y downwards).
fn sample(x: f32, y: f32) -> Rgba {
    let mut c: Rgba = [0.0, 0.0, 0.0, 0.0];
    // Night-sky tile.
    if !in_round_rect(x, y, 0.04, 0.04, 0.96, 0.96, 0.21) {
        return c;
    }
    let t = ((y - 0.04) / 0.92).clamp(0.0, 1.0);
    c = mix(c, [62.0 + (22.0 - 62.0) * t, 44.0 + (18.0 - 44.0) * t, 132.0 + (60.0 - 132.0) * t], 1.0);
    // Moon and stars.
    if in_ellipse(x, y, 0.78, 0.2, 0.085, 0.085) && !in_ellipse(x, y, 0.745, 0.18, 0.075, 0.075) {
        c = mix(c, [255.0, 226.0, 150.0], 1.0);
    }
    for (sx, sy, r) in [(0.2, 0.16, 0.012), (0.33, 0.1, 0.008), (0.6, 0.12, 0.009), (0.14, 0.34, 0.008), (0.88, 0.4, 0.01)] {
        if in_ellipse(x, y, sx, sy, r, r) {
            c = mix(c, [255.0, 255.0, 255.0], 0.85);
        }
    }
    let fur = [20.0, 18.0, 28.0];
    // Tail curling up behind the bar on the right.
    let tail_c = (0.80, 0.56);
    let d = ((x - tail_c.0).powi(2) + (y - tail_c.1).powi(2)).sqrt();
    if ((d - 0.11).abs() < 0.03 && (x > tail_c.0 - 0.02 || y > tail_c.1) && y < 0.74) || in_ellipse(x, y, tail_c.0 - 0.02, tail_c.1 - 0.11, 0.03, 0.03) {
        c = mix(c, fur, 1.0);
    }
    // Ears and head peeking over the bar.
    let ear_l = in_triangle(x, y, (0.27, 0.50), (0.31, 0.22), (0.47, 0.40));
    let ear_r = in_triangle(x, y, (0.73, 0.50), (0.69, 0.22), (0.53, 0.40));
    let head = in_ellipse(x, y, 0.5, 0.6, 0.255, 0.215);
    if ear_l || ear_r || head {
        c = mix(c, fur, 1.0);
    }
    // Pink inside the ears.
    if in_triangle(x, y, (0.31, 0.45), (0.325, 0.29), (0.42, 0.40)) || in_triangle(x, y, (0.69, 0.45), (0.675, 0.29), (0.58, 0.40)) {
        c = mix(c, [190.0, 90.0, 130.0], 0.9);
    }
    // Narrowed, glowing eyes glancing to the side (the sneaky part).
    for ex in [0.405, 0.595] {
        let ey = 0.585;
        if in_ellipse(x, y, ex, ey, 0.072, 0.052) && y > ey - 0.018 {
            c = mix(c, [196.0, 244.0, 92.0], 1.0);
            if in_ellipse(x, y, ex + 0.03, ey + 0.008, 0.013, 0.04) {
                c = mix(c, [16.0, 14.0, 20.0], 1.0);
            }
            if in_ellipse(x, y, ex + 0.012, ey + 0.002, 0.008, 0.008) {
                c = mix(c, [255.0, 255.0, 255.0], 0.9);
            }
        }
        // Heavy upper lid.
        if near_segment(x, y, (ex - 0.075, ey - 0.012), (ex + 0.075, ey - 0.024), 0.008) && in_ellipse(x, y, ex, ey, 0.085, 0.06) {
            c = mix(c, [8.0, 8.0, 12.0], 1.0);
        }
    }
    // Little nose.
    if in_triangle(x, y, (0.475, 0.655), (0.525, 0.655), (0.5, 0.685)) {
        c = mix(c, [220.0, 110.0, 150.0], 1.0);
    }
    // Whiskers.
    for (a, b) in [
        ((0.36, 0.67), (0.17, 0.645)),
        ((0.36, 0.69), (0.18, 0.705)),
        ((0.64, 0.67), (0.83, 0.645)),
        ((0.64, 0.69), (0.82, 0.705)),
    ] {
        if near_segment(x, y, a, b, 0.0055) {
            c = mix(c, [210.0, 205.0, 225.0], 0.85);
        }
    }
    // The blue download bar the cat hides behind, with a white arrow.
    if in_round_rect(x, y, 0.1, 0.72, 0.9, 0.9, 0.06) {
        let tb = ((y - 0.72) / 0.18).clamp(0.0, 1.0);
        c = mix(c, [40.0 - 16.0 * tb, 146.0 - 22.0 * tb, 255.0 - 20.0 * tb], 1.0);
        let arrow_stem = in_round_rect(x, y, 0.485, 0.745, 0.515, 0.83, 0.012);
        let arrow_head = in_triangle(x, y, (0.43, 0.81), (0.57, 0.81), (0.5, 0.875));
        if arrow_stem || arrow_head {
            c = mix(c, [255.0, 255.0, 255.0], 1.0);
        }
    }
    // Front paws gripping the top of the bar.
    for px in [0.3, 0.7] {
        if in_ellipse(x, y, px, 0.735, 0.075, 0.042) && y < 0.765 {
            c = mix(c, fur, 1.0);
        }
        for tx in [-0.035, 0.0, 0.035] {
            if near_segment(x, y, (px + tx, 0.745), (px + tx, 0.762), 0.004) && in_ellipse(x, y, px, 0.735, 0.075, 0.042) {
                c = mix(c, [70.0, 66.0, 84.0], 1.0);
            }
        }
    }
    c
}

/// The icon as RGBA bytes, `size` × `size`.
pub fn render(size: u32) -> Vec<u8> {
    let n = 4;
    let mut out = Vec::with_capacity((size * size * 4) as usize);
    for py in 0..size {
        for px in 0..size {
            let mut acc = [0.0f32; 4];
            for sy in 0..n {
                for sx in 0..n {
                    let x = (px as f32 + (sx as f32 + 0.5) / n as f32) / size as f32;
                    let y = (py as f32 + (sy as f32 + 0.5) / n as f32) / size as f32;
                    let c = sample(x, y);
                    // Premultiply so edges blend cleanly.
                    acc[0] += c[0] * c[3];
                    acc[1] += c[1] * c[3];
                    acc[2] += c[2] * c[3];
                    acc[3] += c[3];
                }
            }
            let k = (n * n) as f32;
            let a = acc[3] / k;
            let un = |v: f32| if a > 0.0 { (v / k / a).round().clamp(0.0, 255.0) as u8 } else { 0 };
            out.extend_from_slice(&[un(acc[0]), un(acc[1]), un(acc[2]), (a * 255.0).round() as u8]);
        }
    }
    out
}

pub fn icon_data(size: u32) -> egui::IconData {
    egui::IconData { rgba: render(size), width: size, height: size }
}

pub fn color_image(size: u32) -> egui::ColorImage {
    egui::ColorImage::from_rgba_unmultiplied([size as usize, size as usize], &render(size))
}

#[cfg(test)]
mod tests {
    #[test]
    fn icon_has_cat_and_clear_corners() {
        let px = super::render(64);
        assert_eq!(px.len(), 64 * 64 * 4);
        assert_eq!(px[3], 0, "corner is transparent");
        // Middle of the head is dark fur.
        let i = ((38 * 64 + 32) * 4) as usize;
        assert!(px[i] < 60 && px[i + 3] == 255);
    }
}
