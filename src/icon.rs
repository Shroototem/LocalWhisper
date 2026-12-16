//! LocalWhisper's own icon: a W drawn as a sound wave.

use tiny_skia::{
    Color, FillRule, GradientStop, LinearGradient, Paint, Path, PathBuilder, Pixmap, Point, Shader,
    SpreadMode, Transform,
};

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Look {
    #[default]
    Ready,
    Recording,
    /// The wave fills up from the left.
    Downloading(u8),
}

/// Heights of the bars, where the whole icon is 1 high.
const BARS: [f32; 5] = [0.56, 0.3, 0.44, 0.3, 0.56];

/// `size` by `size` pixels.
pub fn draw(size: u32, look: Look) -> Option<Pixmap> {
    let mut image = Pixmap::new(size, size)?;
    let scale = Transform::from_scale(size as f32, size as f32);
    let (from, to) = match look {
        Look::Recording => ((255, 106, 61), (236, 28, 92)),
        _ => ((124, 92, 255), (20, 184, 230)),
    };
    let color = |(r, g, b)| Color::from_rgba8(r, g, b, 255);
    let back = Paint {
        shader: LinearGradient::new(
            Point::from_xy(0.1, 0.0),
            Point::from_xy(0.9, 1.0),
            vec![
                GradientStop::new(0.0, color(from)),
                GradientStop::new(1.0, color(to)),
            ],
            SpreadMode::Pad,
            Transform::identity(),
        )?,
        ..Paint::default()
    };
    let square = rounded(0.02, 0.02, 0.96, 0.96, 0.25)?;
    image.fill_path(&square, &back, FillRule::Winding, scale, None);

    // The bars sit on whole pixels, or they would be a blur at the size of a panel.
    let whole = |part: f32| (part * size as f32).round() as u32;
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
        let white = Color::from_rgba8(255, 255, 255, if filled { 255 } else { 90 });
        let paint = Paint {
            shader: Shader::SolidColor(white),
            ..Paint::default()
        };
        let height = centered(whole(height));
        let (x, y) = (left + i as u32 * step, (size - height) / 2);
        let (x, y, w, h) = (x as f32, y as f32, width as f32, height as f32);
        let bar = rounded(x, y, w, h, w / 2.0)?;
        image.fill_path(&bar, &paint, FillRule::Winding, Transform::identity(), None);
    }
    Some(image)
}

fn rounded(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<Path> {
    // How far the handles of a curve reach to look like a quarter circle.
    let k = r * 0.5523;
    let (right, bottom) = (x + w, y + h);
    let mut p = PathBuilder::new();
    p.move_to(x + r, y);
    p.line_to(right - r, y);
    p.cubic_to(right - r + k, y, right, y + r - k, right, y + r);
    p.line_to(right, bottom - r);
    p.cubic_to(
        right,
        bottom - r + k,
        right - r + k,
        bottom,
        right - r,
        bottom,
    );
    p.line_to(x + r, bottom);
    p.cubic_to(x + r - k, bottom, x, bottom - r + k, x, bottom - r);
    p.line_to(x, y + r);
    p.cubic_to(x, y + r - k, x + r - k, y, x + r, y);
    p.close();
    p.finish()
}
