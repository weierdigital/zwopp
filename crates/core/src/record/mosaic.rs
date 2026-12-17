//! Joins frames of content that was scrolled sideways, or both ways, into
//! one image. Unlike [`super::Panorama`], each frame comes with its place:
//! auto-scroll measured how far it moved (see `autoscroll`).
//!
//! Where frames overlap, each pixel is taken from the frame in which it lies
//! furthest from the edges, so a window's rounded corner or a scroll bar at
//! the edge of one frame is covered by the next. Rows and columns of the
//! region that stay in place while the content moves (a fixed header, a
//! sidebar, the scroll bars) are left out.

use image::{Rgba, RgbaImage};

/// The widest and tallest image.
pub const MAX_SIDE: u32 = 30_000;
/// The most pixels in all, about 600 MB in memory.
const MAX_PIXELS: u64 = 150_000_000;
/// Pixels at each end of a line that may be a window's rounded corner.
const CORNER: u32 = 16;
/// Rows and columns this close to the pointer may show hover effects.
const POINTER_REACH: usize = 32;

struct Placed {
    image: RgbaImage,
    /// The frame's top left corner in the page.
    x: i64,
    y: i64,
}

/// How a row (or column) of the region behaved when the content moved
/// across it.
#[derive(Debug, Default, Clone, Copy)]
struct Line {
    still: u32,
    moving: u32,
    /// Looked the same either way (a plain line).
    plain: u32,
}

impl Line {
    /// Stays in place; a plain line counts as still until it was seen to
    /// move.
    fn is_still(self) -> bool {
        self.still > self.moving || (self.moving == 0 && self.plain > 0)
    }
}

pub struct Mosaic {
    frames: Vec<Placed>,
    rows: Vec<Line>,
    columns: Vec<Line>,
    /// The same, judged from moves along the other axis: a row that stays
    /// while the content moves sideways (the horizontal scroll bar). Only
    /// used where moves along the line's own axis are missing.
    rows_across: Vec<Line>,
    columns_across: Vec<Line>,
    /// Where the mouse pointer rests in the region: hover effects show there.
    pointer: Option<(usize, usize)>,
}

impl Mosaic {
    pub fn new(first: &RgbaImage) -> Self {
        let (width, height) = (first.width() as usize, first.height() as usize);
        Self {
            frames: vec![Placed {
                image: first.clone(),
                x: 0,
                y: 0,
            }],
            rows: vec![Line::default(); height],
            columns: vec![Line::default(); width],
            rows_across: vec![Line::default(); height],
            columns_across: vec![Line::default(); width],
            pointer: None,
        }
    }

    /// Adds `frame`, whose content moved by `dx`, `dy` (in the page: right
    /// and down are positive) since the last one. False, and nothing added,
    /// if the image would grow too large.
    pub fn push(&mut self, frame: &RgbaImage, dx: i64, dy: i64) -> bool {
        let last = self.frames.last().expect("never empty");
        if frame.dimensions() != last.image.dimensions() {
            return true;
        }
        let (x, y) = (last.x + dx, last.y + dy);
        let (width, height) = self.extent_with(x, y);
        if width > u64::from(MAX_SIDE)
            || height > u64::from(MAX_SIDE)
            || width * height > MAX_PIXELS
        {
            return false;
        }
        let before = last.image.clone();
        self.learn(&before, frame, dx, dy);
        self.frames.push(Placed {
            image: frame.clone(),
            x,
            y,
        });
        true
    }

    /// The pointer rests at `x`, `y` of the region: what lies in its row or
    /// column (a highlighted table row, a tooltip) is taken from other
    /// frames where possible.
    pub fn set_pointer(&mut self, x: u32, y: u32) {
        self.pointer = Some((x as usize, y as usize));
    }

    /// Learns from two frames `dx`, `dy` apart (a move along one axis
    /// only) which rows and columns stay in place; also for frames that
    /// were not added one after the other.
    pub fn learn(&mut self, before: &RgbaImage, now: &RgbaImage, dx: i64, dy: i64) {
        if before.dimensions() != now.dimensions() {
            return;
        }
        if dy != 0 && dx == 0 {
            learn(&mut self.rows, now, before, dy, Orientation::Rows);
            learn_across(
                &mut self.columns_across,
                now,
                before,
                dy,
                Orientation::Columns,
            );
        }
        if dx != 0 && dy == 0 {
            learn(&mut self.columns, now, before, dx, Orientation::Columns);
            learn_across(&mut self.rows_across, now, before, dx, Orientation::Rows);
        }
    }

    /// The size of the joined image so far.
    pub fn size(&self) -> (u32, u32) {
        let last = self.frames.last().expect("never empty");
        let (width, height) = self.extent_with(last.x, last.y);
        (width as u32, height as u32)
    }

    /// Width and height of the page area the frames cover, with one more at
    /// `x`, `y`.
    fn extent_with(&self, x: i64, y: i64) -> (u64, u64) {
        let (left, right, top, bottom) =
            self.frames.iter().fold((x, x, y, y), |(l, r, t, b), f| {
                (l.min(f.x), r.max(f.x), t.min(f.y), b.max(f.y))
            });
        let (x0, x1, y0, y1) = self.content();
        (
            (right - left) as u64 + (x1 - x0) as u64,
            (bottom - top) as u64 + (y1 - y0) as u64,
        )
    }

    /// The part of the region that moves with the content: columns x0..x1,
    /// rows y0..y1.
    fn content(&self) -> (usize, usize, usize, usize) {
        let span = |lines: &[Line]| {
            let leading = lines.iter().take_while(|l| l.is_still()).count();
            let trailing = lines.iter().rev().take_while(|l| l.is_still()).count();
            if leading + trailing >= lines.len() {
                (0, lines.len())
            } else {
                (leading, lines.len() - trailing)
            }
        };
        let unknown = |lines: &[Line]| lines.iter().all(|l| l.still + l.moving + l.plain == 0);
        let pick = |own: &'_ [Line], across: &'_ [Line]| {
            if unknown(own) {
                span(across)
            } else {
                span(own)
            }
        };
        let (x0, x1) = pick(&self.columns, &self.columns_across);
        let (y0, y1) = pick(&self.rows, &self.rows_across);
        (x0, x1, y0, y1)
    }

    pub fn finish(self) -> RgbaImage {
        self.finish_within(None, None)
    }

    /// The joined image, only up to `right` and `bottom` in the page (where
    /// the first frame's corner is 0, 0) where given: for content that goes
    /// on empty.
    pub fn finish_within(self, right: Option<i64>, bottom: Option<i64>) -> RgbaImage {
        let (x0, x1, y0, y1) = self.content();
        let left = self.frames.iter().map(|f| f.x).min().expect("never empty");
        let top = self.frames.iter().map(|f| f.y).min().expect("never empty");
        let (full_width, full_height) = self.size();
        let limit = |end: Option<i64>, start: i64, full: u32| {
            end.map_or(full, |end| (end - start).clamp(1, i64::from(full)) as u32)
        };
        let width = limit(right, left + x0 as i64, full_width);
        let height = limit(bottom, top + y0 as i64, full_height);
        let mut image = RgbaImage::from_pixel(width, height, Rgba([0, 0, 0, 0]));
        // How far from its frame's edges each pixel was taken (0: not yet).
        let mut depth = vec![0u64; width as usize * height as usize];
        for frame in &self.frames {
            let (ox, oy) = ((frame.x - left) as usize, (frame.y - top) as usize);
            for cy in y0..y1 {
                if oy + cy - y0 >= height as usize {
                    break;
                }
                let from_edge_y = (cy - y0).min(y1 - 1 - cy) as u64;
                let row = (oy + cy - y0) * width as usize;
                let near_row = self
                    .pointer
                    .is_some_and(|(_, py)| cy.abs_diff(py) <= POINTER_REACH);
                for cx in x0..x1.min((width as usize + x0).saturating_sub(ox)) {
                    let from_edge_x = (cx - x0).min(x1 - 1 - cx) as u64;
                    // Furthest from the nearest edge; on a tie (the outer
                    // rows), furthest from the other one.
                    let mut nearest = 1 + from_edge_x.min(from_edge_y);
                    if near_row
                        || self
                            .pointer
                            .is_some_and(|(px, _)| cx.abs_diff(px) <= POINTER_REACH)
                    {
                        nearest = nearest.div_ceil(8);
                    }
                    let d = (nearest << 32) + from_edge_x + from_edge_y;
                    let at = row + ox + cx - x0;
                    if d > depth[at] {
                        depth[at] = d;
                        let (px, py) = ((ox + cx - x0) as u32, (oy + cy - y0) as u32);
                        image.put_pixel(px, py, *frame.image.get_pixel(cx as u32, cy as u32));
                    }
                }
            }
        }
        fill_gaps(&mut image, &depth);
        super::fill_corners(&mut image);
        image
    }
}

/// Fills what no frame showed – the end of a row that stopped early where
/// the rows further down went on (data that gets wider further down) –
/// with the pixel to its left, so the lines of empty cells go on.
fn fill_gaps(image: &mut RgbaImage, depth: &[u64]) {
    let width = image.width() as usize;
    for y in 0..image.height() {
        let mut last = None;
        for x in 0..image.width() {
            if depth[y as usize * width + x as usize] > 0 {
                last = Some(*image.get_pixel(x, y));
            } else if let Some(pixel) = last {
                image.put_pixel(x, y, pixel);
            }
        }
    }
}

#[derive(Clone, Copy)]
enum Orientation {
    Rows,
    Columns,
}

/// Counts which lines of the region stayed in place and which moved along
/// when the content moved by `shift` between `before` and `now`.
fn learn(
    lines: &mut [Line],
    now: &RgbaImage,
    before: &RgbaImage,
    shift: i64,
    orientation: Orientation,
) {
    let (width, height) = (now.width() as i64, now.height() as i64);
    let (count, length) = match orientation {
        Orientation::Rows => (height, width),
        Orientation::Columns => (width, height),
    };
    let pixel = |image: &RgbaImage, line: i64, at: i64| match orientation {
        Orientation::Rows => *image.get_pixel(at as u32, line as u32),
        Orientation::Columns => *image.get_pixel(line as u32, at as u32),
    };
    for (index, stats) in lines.iter_mut().enumerate().take(count as usize) {
        let line = index as i64;
        let moved = line + shift;
        let (mut same_place, mut moved_along) = (0, 0);
        for at in 0..length {
            let p = pixel(now, line, at);
            same_place += i64::from(p == pixel(before, line, at));
            if (0..count).contains(&moved) {
                moved_along += i64::from(p == pixel(before, moved, at));
            }
        }
        let stayed = same_place * 100 >= length * 95;
        let along = (0..count).contains(&moved) && moved_along * 10 >= length * 9;
        match (stayed, along) {
            (true, false) => stats.still += 1,
            (false, true) => stats.moving += 1,
            (true, true) => stats.plain += 1,
            (false, false) => {}
        }
    }
}

/// Like [`learn`], for a move by `shift` across the lines (rows when the
/// content moved sideways): a line that stays and is not plain stands still,
/// one whose content moved along moves; a plain one, or one that changed
/// otherwise (a scroll bar fading out), says nothing.
fn learn_across(
    lines: &mut [Line],
    now: &RgbaImage,
    before: &RgbaImage,
    shift: i64,
    orientation: Orientation,
) {
    let (width, height) = (now.width(), now.height());
    let (count, length) = match orientation {
        Orientation::Rows => (height, width),
        Orientation::Columns => (width, height),
    };
    let pixel = |image: &RgbaImage, line: u32, at: u32| match orientation {
        Orientation::Rows => *image.get_pixel(at, line),
        Orientation::Columns => *image.get_pixel(line, at),
    };
    // A window's rounded corners at the ends do not make a line less plain.
    let inner = if length > 4 * CORNER {
        CORNER..length - CORNER
    } else {
        0..length
    };
    for (line, stats) in (0..count).zip(lines.iter_mut()) {
        let first = pixel(now, line, inner.start);
        let (mut same_place, mut plain, mut along, mut overlap) = (0, true, 0, 0);
        for at in 0..length {
            let p = pixel(now, line, at);
            same_place += u32::from(p == pixel(before, line, at));
            plain &= !inner.contains(&at) || p == first;
            let moved = i64::from(at) + shift;
            if (0..i64::from(length)).contains(&moved) {
                overlap += 1;
                along += u32::from(p == pixel(before, line, moved as u32));
            }
        }
        if same_place * 100 >= length * 95 {
            // Plain lines look the same however the content moves.
            if !plain {
                stats.still += 1;
            }
        } else if overlap > 0 && along * 10 >= overlap * 9 {
            stats.moving += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Like `assert_eq!`, but names the first pixel that differs.
    #[track_caller]
    fn assert_same(joined: &RgbaImage, expected: &RgbaImage) {
        assert_eq!(joined.dimensions(), expected.dimensions(), "size");
        if let Some((x, y, p)) = joined
            .enumerate_pixels()
            .find(|(x, y, p)| *p != expected.get_pixel(*x, *y))
        {
            panic!(
                "pixel {x}, {y}: {:?}, expected {:?}",
                p.0,
                expected.get_pixel(x, y).0
            );
        }
    }

    /// A page where every pixel looks different.
    fn page(width: u32, height: u32) -> RgbaImage {
        RgbaImage::from_fn(width, height, |x, y| {
            Rgba([
                (x % 251) as u8,
                (y % 251) as u8,
                ((x / 251) * 16 + y / 251) as u8,
                255,
            ])
        })
    }

    fn view(page: &RgbaImage, x: u32, y: u32) -> RgbaImage {
        image::imageops::crop_imm(page, x, y, 100, 80).to_image()
    }

    #[test]
    fn a_grid_scanned_like_a_lawn_mower_joins_into_the_page() {
        let page = page(300, 240);
        let mut mosaic = Mosaic::new(&view(&page, 0, 0));
        let (mut x, mut y) = (0i64, 0i64);
        let mut go = |mosaic: &mut Mosaic, nx: i64, ny: i64| {
            assert!(mosaic.push(&view(&page, nx as u32, ny as u32), nx - x, ny - y));
            (x, y) = (nx, ny);
        };
        // Right, down, left in other steps, down, right, down, left.
        for (nx, ny) in [
            (60, 0),
            (130, 0),
            (200, 0),
            (200, 50),
            (150, 50),
            (90, 50),
            (33, 50),
            (0, 50),
        ] {
            go(&mut mosaic, nx, ny);
        }
        for (nx, ny) in [
            (0, 110),
            (70, 110),
            (140, 110),
            (200, 110),
            (200, 160),
            (120, 160),
            (40, 160),
            (0, 160),
        ] {
            go(&mut mosaic, nx, ny);
        }
        assert_same(&mosaic.finish(), &page);
    }

    #[test]
    fn a_fixed_header_and_the_scroll_bars_are_left_out() {
        let page = page(300, 240);
        // Header in the top 10 rows, scroll bar in the right 5 columns.
        let view = |x: u32, y: u32| {
            RgbaImage::from_fn(100, 80, |cx, cy| {
                if cy < 10 {
                    Rgba([200, 0, 0, 255])
                } else if cx >= 95 {
                    Rgba([90, 90, 90, if cy.is_multiple_of(7) { 255 } else { 254 }])
                } else {
                    *page.get_pixel(x + cx, y + cy)
                }
            })
        };
        let mut mosaic = Mosaic::new(&view(0, 0));
        assert!(mosaic.push(&view(50, 0), 50, 0));
        assert!(mosaic.push(&view(100, 0), 50, 0));
        assert!(mosaic.push(&view(100, 40), 0, 40));
        assert!(mosaic.push(&view(50, 40), -50, 0));
        assert!(mosaic.push(&view(0, 40), -50, 0));
        let joined = mosaic.finish();
        // Columns 0..195 of the page, rows 10..110.
        assert_eq!(joined.dimensions(), (195, 110));
        for (x, y, p) in joined.enumerate_pixels() {
            assert_eq!(p, page.get_pixel(x, y + 10), "pixel {x}, {y}");
        }
    }

    #[test]
    fn the_scroll_bar_below_content_that_only_goes_sideways_is_left_out() {
        let page = page(400, 70);
        // The bottom 6 rows: a scroll bar whose thumb moves along.
        // And rounded corners in the top rows, which stay too.
        let view = |x: u32| {
            RgbaImage::from_fn(100, 76, |cx, cy| {
                if cy < 4 && cx.min(99 - cx) + cy < 4 {
                    Rgba([30, 30, 30, 255])
                } else if cy >= 70 {
                    let thumb = x / 30;
                    if (thumb..thumb + 25).contains(&cx) {
                        Rgba([90, 90, 90, 255])
                    } else {
                        Rgba([230, 230, 230, 255])
                    }
                } else {
                    *page.get_pixel(x + cx, cy)
                }
            })
        };
        let mut mosaic = Mosaic::new(&view(0));
        for x in (60..=300).step_by(60) {
            assert!(mosaic.push(&view(x), 60, 0));
        }
        let joined = mosaic.finish();
        assert_eq!(joined.dimensions(), page.dimensions());
        // Only the outermost corners, which no other frame shows, keep them.
        for (x, y, p) in joined.enumerate_pixels() {
            if y >= 4 || (4..396).contains(&x) {
                assert_eq!(p, page.get_pixel(x, y), "pixel {x}, {y}");
            }
        }
    }

    #[test]
    fn gaps_go_on_with_the_pixel_to_their_left() {
        let mut image = RgbaImage::from_pixel(4, 2, Rgba([0, 0, 0, 0]));
        image.put_pixel(0, 0, Rgba([9, 9, 9, 255]));
        image.put_pixel(1, 0, Rgba([7, 7, 7, 255]));
        image.put_pixel(0, 1, Rgba([5, 5, 5, 255]));
        let depth = [1, 1, 0, 0, 1, 0, 0, 0];
        fill_gaps(&mut image, &depth);
        assert_eq!(image.get_pixel(3, 0), &Rgba([7, 7, 7, 255]));
        assert_eq!(image.get_pixel(3, 1), &Rgba([5, 5, 5, 255]));
    }
}
