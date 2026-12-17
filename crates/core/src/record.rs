//! Recordings of a screen region over time: a panorama of content scrolled
//! through the region, and animated GIFs of click sequences.
//!
//! Both are fed frames of the same region (see `capture::capture_region`);
//! the capture loop lives in the app, everything here is plain image work.

use gif::{DisposalMethod, Encoder, Frame, Repeat};
use image::{Rgba, RgbaImage};

use crate::Result;

pub mod autoscroll;
mod mosaic;
mod panorama;

pub use mosaic::Mosaic;

/// Rows and columns at the corners of a joined image that may show a
/// window's rounded corner.
const CORNER: u32 = 12;

/// Fills in the window's rounded corners that the region may show at the
/// corners of a joined image: where a row at the top or bottom is one plain
/// colour inside, its ends get that colour too. Rows with more inside (an
/// image, a border) are left alone.
fn fill_corners(image: &mut RgbaImage) {
    let (width, height) = image.dimensions();
    if width <= 4 * CORNER || height <= 2 * CORNER {
        return;
    }
    for y in (0..CORNER).chain(height - CORNER..height) {
        let colour = *image.get_pixel(CORNER, y);
        if (CORNER..width - CORNER).all(|x| *image.get_pixel(x, y) == colour) {
            for x in (0..CORNER).chain(width - CORNER..width) {
                image.put_pixel(x, y, colour);
            }
        }
    }
}
pub use panorama::{MAX_PANORAMA_HEIGHT, Panorama, Step};

/// The longest GIF recording.
pub const MAX_GIF_SECONDS: u64 = 60;

/// GIF speed (1–30): lower picks better colours, but takes longer per frame.
const GIF_SPEED: i32 = 10;

/// Writes frames of a region as an endlessly looping GIF. Each frame only
/// stores the rectangle that changed, so a recording of clicks in a mostly
/// still window stays small; identical frames just lengthen the one before.
pub struct GifRecorder {
    encoder: Encoder<Vec<u8>>,
    /// The region as the GIF shows it after the last written frame.
    screen: Option<RgbaImage>,
    /// The latest frame, written once its duration is known.
    pending: Option<(Frame<'static>, u64)>,
}

impl GifRecorder {
    pub fn new(width: u32, height: u32) -> Result<Self> {
        let mut encoder = Encoder::new(Vec::new(), width as u16, height as u16, &[])?;
        encoder.set_repeat(Repeat::Infinite)?;
        Ok(Self {
            encoder,
            screen: None,
            pending: None,
        })
    }

    /// Adds `frame`, shown from `ms` milliseconds after the start.
    pub fn push(&mut self, frame: &RgbaImage, ms: u64) -> Result<()> {
        let changed = match &self.screen {
            None => Some((0, 0, frame.width(), frame.height())),
            Some(screen) => changed_area(screen, frame),
        };
        let Some((x, y, width, height)) = changed else {
            return Ok(());
        };
        let mut part = image::imageops::crop_imm(frame, x, y, width, height)
            .to_image()
            .into_raw();
        let mut gif_frame =
            Frame::from_rgba_speed(width as u16, height as u16, &mut part, GIF_SPEED);
        gif_frame.left = x as u16;
        gif_frame.top = y as u16;
        gif_frame.dispose = DisposalMethod::Keep;
        self.write_pending(ms)?;
        self.pending = Some((gif_frame, ms));
        self.screen = Some(frame.clone());
        Ok(())
    }

    /// The GIF, with the last frame shown until `ms`.
    pub fn finish(mut self, ms: u64) -> Result<Vec<u8>> {
        self.write_pending(ms)?;
        Ok(self.encoder.into_inner()?)
    }

    fn write_pending(&mut self, until: u64) -> Result<()> {
        if let Some((mut frame, since)) = self.pending.take() {
            // In hundredths of a second; browsers show shorter delays slower.
            frame.delay =
                ((until.saturating_sub(since) / 10).max(2)).min(u64::from(u16::MAX)) as u16;
            self.encoder.write_frame(&frame)?;
        }
        Ok(())
    }
}

/// The rectangle (x, y, width, height) in which `a` and `b` differ, if they do.
fn changed_area(a: &RgbaImage, b: &RgbaImage) -> Option<(u32, u32, u32, u32)> {
    let width = a.width() as usize;
    let stride = width * 4;
    let (a, b) = (a.as_raw(), b.as_raw());
    let rows: Vec<usize> = (0..a.len() / stride)
        .filter(|&row| a[row * stride..][..stride] != b[row * stride..][..stride])
        .collect();
    let (&first, &last) = (rows.first()?, rows.last()?);
    let (mut left, mut right) = (width, 0);
    for &row in &rows {
        let (ra, rb) = (&a[row * stride..][..stride], &b[row * stride..][..stride]);
        let differs = |x: &usize| ra[x * 4..x * 4 + 4] != rb[x * 4..x * 4 + 4];
        if let Some(x) = (0..left).find(differs) {
            left = x;
        }
        if let Some(x) = (right..width).rev().find(differs) {
            right = x;
        }
    }
    Some((
        left as u32,
        first as u32,
        (right.max(left) - left + 1) as u32,
        (last - first + 1) as u32,
    ))
}

/// The arrow of the mouse pointer: `#` outline, `o` fill.
const POINTER: [&str; 19] = [
    "#",
    "##",
    "#o#",
    "#oo#",
    "#ooo#",
    "#oooo#",
    "#ooooo#",
    "#oooooo#",
    "#ooooooo#",
    "#oooooooo#",
    "#ooooooooo#",
    "#oooooo#####",
    "#ooo#oo#",
    "#oo# #oo#",
    "#o#  #oo#",
    "##    #oo#",
    "#     #oo#",
    "       #oo#",
    "        ##",
];

/// Draws the mouse pointer with its tip at (`x`, `y`), `scale` times the
/// size of the usual arrow; `pressed` puts a yellow ring around the tip, so a
/// click shows in a recording.
pub fn draw_pointer(frame: &mut RgbaImage, x: i32, y: i32, scale: u32, pressed: bool) {
    let scale = scale.max(1) as i32;
    if pressed {
        let radius = 14 * scale;
        for dy in -radius..=radius {
            for dx in -radius..=radius {
                let distance = ((dx * dx + dy * dy) as f32).sqrt();
                if distance <= radius as f32 {
                    // A ring that fades towards the middle.
                    let alpha = 0.25 + 0.45 * (distance / radius as f32);
                    blend(frame, x + dx, y + dy, Rgba([255, 200, 0, 255]), alpha);
                }
            }
        }
    }
    for (row, line) in POINTER.iter().enumerate() {
        for (column, c) in line.chars().enumerate() {
            let color = match c {
                '#' => Rgba([0, 0, 0, 255]),
                'o' => Rgba([255, 255, 255, 255]),
                _ => continue,
            };
            for sy in 0..scale {
                for sx in 0..scale {
                    let px = x + column as i32 * scale + sx;
                    let py = y + row as i32 * scale + sy;
                    blend(frame, px, py, color, 1.0);
                }
            }
        }
    }
}

fn blend(frame: &mut RgbaImage, x: i32, y: i32, color: Rgba<u8>, alpha: f32) {
    if x < 0 || y < 0 || x >= frame.width() as i32 || y >= frame.height() as i32 {
        return;
    }
    let pixel = frame.get_pixel_mut(x as u32, y as u32);
    for i in 0..3 {
        let mixed = f32::from(pixel.0[i]) * (1.0 - alpha) + f32::from(color.0[i]) * alpha;
        pixel.0[i] = mixed.round() as u8;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounded_corners_are_filled_where_the_rows_are_plain() {
        // White rows, a dark rounded corner top left and bottom right, and a
        // last row with a line along it, which stays as it is.
        let mut image = RgbaImage::from_fn(100, 40, |x, y| {
            if y == 39 && x % 2 == 0 {
                Rgba([0, 0, 255, 255])
            } else if x + y < 6 || (y <= 38 && (99 - x) + (38 - y) < 6) {
                Rgba([20, 20, 20, 255])
            } else {
                Rgba([255, 255, 255, 255])
            }
        });
        let line = *image.get_pixel(0, 39);
        fill_corners(&mut image);
        for (x, y, p) in image.enumerate_pixels() {
            let expected = if y == 39 && x % 2 == 0 {
                line
            } else {
                Rgba([255, 255, 255, 255])
            };
            assert_eq!(*p, expected, "pixel {x}, {y}");
        }
    }

    #[test]
    fn gif_frames_store_only_what_changed() {
        let still = RgbaImage::from_pixel(40, 30, Rgba([200, 200, 200, 255]));
        let mut clicked = still.clone();
        draw_pointer(&mut clicked, 10, 5, 1, true);
        let mut gif = GifRecorder::new(40, 30).unwrap();
        gif.push(&still, 0).unwrap();
        gif.push(&still, 100).unwrap();
        gif.push(&clicked, 500).unwrap();
        let bytes = gif.finish(900).unwrap();

        let mut options = gif::DecodeOptions::new();
        options.set_color_output(gif::ColorOutput::RGBA);
        let mut decoder = options.read_info(bytes.as_slice()).unwrap();
        let mut frames = Vec::new();
        while let Some(frame) = decoder.read_next_frame().unwrap() {
            frames.push((
                frame.left,
                frame.top,
                frame.width,
                frame.height,
                frame.delay,
            ));
        }
        // The still frame twice is one frame of 0.5 s; the click only redraws around it.
        assert_eq!(frames[0], (0, 0, 40, 30, 50));
        let (left, top, width, height, delay) = frames[1];
        assert_eq!(delay, 40);
        assert!(width < 40 && height < 30, "{frames:?}");
        assert!(left <= 10 && top <= 5);
        assert_eq!(frames.len(), 2);
    }

    #[test]
    fn changed_area_is_tight() {
        let a = RgbaImage::new(10, 10);
        let mut b = a.clone();
        assert_eq!(changed_area(&a, &b), None);
        b.put_pixel(2, 3, Rgba([1, 0, 0, 0]));
        b.put_pixel(6, 7, Rgba([1, 0, 0, 0]));
        assert_eq!(changed_area(&a, &b), Some((2, 3, 5, 5)));
    }
}
