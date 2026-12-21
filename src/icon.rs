//! LocalWhisper's own drawings: the icon, a W drawn as a sound wave, and what the overlay is made
//! of. Everything is a rectangle with rounded corners, so that is all this can draw.

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Look {
    #[default]
    Ready,
    Recording,
    /// The wave fills up from the left.
    Downloading(u8),
}

/// Pixels as premultiplied RGBA, row by row.
pub struct Picture {
    width: u32,
    pub data: Vec<u8>,
}

impl Picture {
    pub fn new(width: u32, height: u32) -> Self {
        let data = vec![0; (width * height * 4) as usize];
        Self { width, data }
    }

    /// Not premultiplied, as icons are handed over.
    pub fn straight(&self) -> impl Iterator<Item = [u8; 4]> {
        self.data.chunks_exact(4).map(|p| {
            let straight = |c: u8| match p[3] {
                0 => 0,
                a => ((u32::from(c) * 255 + u32::from(a) / 2) / u32::from(a)).min(255) as u8,
            };
            [straight(p[0]), straight(p[1]), straight(p[2]), p[3]]
        })
    }

    /// Paint a rectangle with corners of radius `r`, smoothed at the edges. With `line`, only its
    /// outline that wide. `color` gives the RGBA at a point.
    pub fn rounded(
        &mut self,
        [x, y, w, h]: [f32; 4],
        r: f32,
        line: Option<f32>,
        color: impl Fn(f32, f32) -> [f32; 4],
    ) {
        let (half_w, half_h) = (w / 2.0, h / 2.0);
        let (center_x, center_y) = (x + half_w, y + half_h);
        let r = r.min(half_w).min(half_h);
        let rows = (self.data.len() / 4) as u32 / self.width;
        let reach = line.unwrap_or(0.0) + 1.0;
        let span = |from: f32, to: f32, end: u32| {
            ((from - reach).floor().max(0.0) as u32)
                ..((to + reach).ceil().clamp(0.0, end as f32) as u32)
        };
        for py in span(y, y + h, rows) {
            for px in span(x, x + w, self.width) {
                let (cx, cy) = (px as f32 + 0.5, py as f32 + 0.5);
                // How far the pixel's center is outside the shape, negative inside.
                let dx = (cx - center_x).abs() - (half_w - r);
                let dy = (cy - center_y).abs() - (half_h - r);
                let outside = dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - r;
                let cover = match line {
                    Some(width) => width / 2.0 + 0.5 - outside.abs(),
                    None => 0.5 - outside,
                };
                let [red, green, blue, alpha] = color(cx, cy);
                let alpha = alpha * cover.clamp(0.0, 1.0);
                if alpha <= 0.0 {
                    continue;
                }
                let at = ((py * self.width + px) * 4) as usize;
                let pixel = &mut self.data[at..at + 4];
                for (old, new) in pixel.iter_mut().zip([red, green, blue, 1.0]) {
                    let mixed = new * alpha * 255.0 + f32::from(*old) * (1.0 - alpha);
                    *old = mixed.round().clamp(0.0, 255.0) as u8;
                }
            }
        }
    }
}

/// Heights of the bars, where the whole icon is 1 high.
const BARS: [f32; 5] = [0.56, 0.3, 0.44, 0.3, 0.56];

/// `size` by `size` pixels.
pub fn draw(size: u32, look: Look) -> Picture {
    let mut image = Picture::new(size, size);
    let s = size as f32;
    let (from, to) = match look {
        Look::Recording => ([255.0, 106.0, 61.0], [236.0, 28.0, 92.0]),
        _ => ([124.0, 92.0, 255.0], [20.0, 184.0, 230.0]),
    };
    // From the top left to the bottom right, along (0.1, 0) to (0.9, 1).
    let gradient = |x: f32, y: f32| {
        let (dx, dy) = (0.8, 1.0);
        let t = ((x / s - 0.1) * dx + y / s * dy) / (dx * dx + dy * dy);
        let t = t.clamp(0.0, 1.0);
        let [r, g, b] = [0, 1, 2].map(|i| (from[i] + (to[i] - from[i]) * t) / 255.0);
        [r, g, b, 1.0]
    };
    image.rounded(
        [0.02, 0.02, 0.96, 0.96].map(|v| v * s),
        0.25 * s,
        None,
        gradient,
    );

    // The bars sit on whole pixels, or they would be a blur at the size of a panel.
    let whole = |part: f32| (part * s).round() as u32;
    // Both sides of a centered thing get the same margin.
    let centered = |length: u32| length + (size - length) % 2;
    let width = centered(whole(0.095).max(1));
    let step = whole(0.15).max(width + 1);
    let left = (size - width) / 2 - 2 * step;
    for (i, height) in BARS.into_iter().enumerate() {
        let filled = match look {
            Look::Downloading(percent) => usize::from(percent) * BARS.len() > i * 100,
            _ => true,
        };
        let white = [1.0, 1.0, 1.0, if filled { 1.0 } else { 90.0 / 255.0 }];
        let height = centered(whole(height));
        let (x, y) = (left + i as u32 * step, (size - height) / 2);
        let bar = [x, y, width, height].map(|v| v as f32);
        image.rounded(bar, width as f32 / 2.0, None, |_, _| white);
    }
    image
}
