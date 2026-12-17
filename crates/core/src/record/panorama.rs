//! Joins frames of a region whose content is scrolled down into one tall
//! image (see `docs/adr/0009-capture-modes.md`).
//!
//! Every frame is placed by finding how far its content moved against the
//! frame before. A row of the page is then seen in several frames, at
//! different heights of the region; each of its pixels takes the value most
//! of these sightings agree on. So what does not move with the content gets
//! outvoted: a window's rounded corner, a floating button, a hover effect, or
//! a frame caught half drawn while the app repainted. Rows that stay in place
//! (a fixed header or footer) are not sightings at all and appear once.
//! Columns at the sides that do not move with the content (a scroll bar, a
//! fixed sidebar) are cut off.

use std::collections::{HashSet, VecDeque};

use image::RgbaImage;

/// The tallest panorama, in pixels; the editor's canvas allows little more.
pub const MAX_PANORAMA_HEIGHT: u32 = 30_000;

/// What a frame did to a [`Panorama`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// This many rows were joined for good.
    Added(u32),
    /// Nothing new for good: nothing scrolled, or the new rows still wait
    /// for a second sighting.
    Same,
    /// No overlap with the last frames: scrolled too far at once, or up.
    Lost,
    /// [`MAX_PANORAMA_HEIGHT`] is reached.
    Full,
}

/// The overlap that has to match, at least: this many rows, or an eighth of
/// the scrolling part.
const MIN_OVERLAP: usize = 8;
/// Rows are compared in this many vertical stripes, so something that moves
/// on its own (a scroll bar's thumb) only spoils its stripe.
const STRIPES: usize = 16;
/// Share of stripes in the overlap that has to match (in tenths); slack for
/// the scroll bar and for content that changes while scrolling.
const MATCHING_TENTHS: usize = 8;
/// Rows with more than one colour that have to match, so a shift is not
/// found in blank space alone.
const MIN_DISTINCT_ROWS: usize = 4;
/// Share of the overlap's rows (in hundredths) whose content pixels have to
/// be equal for a found shift to count: a frame caught half drawn fails it.
const VERIFIED_HUNDREDTHS: usize = 90;
/// Frames kept for voting. A row leaves the vote when it can no longer be
/// seen; this only bounds the memory.
const MAX_FRAMES: usize = 6;
/// Rows next to a fixed header or footer that its shadow may darken.
const SHADOW: usize = 12;
/// A new frame is placed against this many of the latest frames.
const REFERENCES: usize = 3;

/// A frame and where its top row lies in the page.
struct Placed {
    image: RgbaImage,
    top: usize,
    /// Captured twice in a row alike, so not caught while being redrawn.
    settled: bool,
}

/// How a column of the region behaved over all compared frames.
#[derive(Debug, Default, Clone, Copy)]
struct Column {
    /// Pixels that changed between two frames ...
    changed: u32,
    /// ... and of these, the ones that moved along with the content.
    followed: u32,
}

impl Column {
    /// Changes in it move with the content (most do; a scroll bar's do not).
    fn moves_with_content(self) -> bool {
        self.changed > 0 && self.followed * 10 >= self.changed * 9
    }
}

pub struct Panorama {
    width: usize,
    height: usize,
    /// Kept for the header, until it is known.
    first: RgbaImage,
    /// Page rows above `body_start` are the first frame's fixed header.
    body_start: Option<usize>,
    /// Rows of the page from `body_start` on, decided for good (RGBA).
    body: Vec<u8>,
    /// The latest frames, oldest first, each further down the page.
    frames: VecDeque<Placed>,
    columns: Vec<Column>,
    /// Per row of the region: in how many compared pairs it stood still
    /// while the content moved (a fixed header or footer).
    still_rows: Vec<u32>,
    /// ... in how many it clearly moved along with the content ...
    moving_rows: Vec<u32>,
    /// ... and in how many it looked the same either way (a plain row).
    plain_rows: Vec<u32>,
    pairs: u32,
}

impl Panorama {
    pub fn new(first: &RgbaImage) -> Self {
        let (width, height) = (first.width() as usize, first.height() as usize);
        Self {
            width,
            height,
            first: first.clone(),
            body_start: None,
            body: Vec::new(),
            frames: VecDeque::from([Placed {
                image: first.clone(),
                top: 0,
                // The region was still while it was being picked.
                settled: true,
            }]),
            columns: vec![Column::default(); width],
            still_rows: vec![0; height],
            moving_rows: vec![0; height],
            plain_rows: vec![0; height],
            pairs: 0,
        }
    }

    /// The height joined for good so far.
    pub fn height(&self) -> u32 {
        match self.body_start {
            Some(start) => (start + self.body_rows()) as u32,
            None => self.height as u32,
        }
    }

    fn stride(&self) -> usize {
        self.width * 4
    }

    fn body_rows(&self) -> usize {
        self.body.len() / self.stride()
    }

    /// The first page row not decided yet.
    fn decided(&self) -> usize {
        self.body_start.unwrap_or(0) + self.body_rows()
    }

    pub fn push(&mut self, frame: &RgbaImage) -> Step {
        let newest = self.frames.back_mut().expect("never empty");
        if frame.dimensions() != newest.image.dimensions() {
            return Step::Same;
        }
        if *frame == newest.image {
            if newest.settled {
                return Step::Same;
            }
            newest.settled = true;
            return match self.decide(None) {
                0 => Step::Same,
                added => Step::Added(added),
            };
        }
        if self.height() >= MAX_PANORAMA_HEIGHT {
            return Step::Full;
        }
        // Placed against the latest frames; where they disagree (one was
        // caught half drawn), the place most matching rows support wins.
        let mut found: Option<(usize, usize, usize)> = None;
        for index in (0..self.frames.len()).rev().take(REFERENCES) {
            if let Some((shift, support)) = self.verified_shift(&self.frames[index].image, frame)
                && found.is_none_or(|(_, _, most)| support > most)
            {
                found = Some((index, shift, support));
            }
        }
        let found = found.map(|(index, shift, _)| (index, shift));
        let Some((index, shift)) = found else {
            // Something moving on its own (a spinner, a blinking caret) while
            // the content stands still is not a lost frame.
            return if self.barely_differs(frame) {
                Step::Same
            } else {
                Step::Lost
            };
        };
        self.learn(index, frame, shift);
        let top = self.frames[index].top + shift;
        self.frames.truncate(index + 1);
        self.frames.push_back(Placed {
            image: frame.clone(),
            top,
            settled: false,
        });
        if self.body_start.is_none() {
            self.body_start = Some(self.leading_still_rows());
        }
        let header = self.body_start.unwrap_or(0);
        // Rows only the oldest frame still shows are decided now.
        let mut added = 0;
        if self.frames.len() > MAX_FRAMES {
            added += self.decide(Some(self.frames[1].top + header));
            self.frames.pop_front();
        }
        // So are rows that scrolled out of the region (or under its header).
        added += self.decide(Some(top + header));
        if added > 0 {
            Step::Added(added)
        } else {
            Step::Same
        }
    }

    /// `frame` differs from the newest one in a few rows only.
    fn barely_differs(&self, frame: &RgbaImage) -> bool {
        let stride = self.stride();
        let newest = self.frames.back().expect("never empty").image.as_raw();
        let differing = frame
            .as_raw()
            .chunks_exact(stride)
            .zip(newest.chunks_exact(stride))
            .filter(|(a, b)| a != b)
            .count();
        differing * 10 <= self.height
    }

    /// The panorama: the fixed header once, the page, the fixed footer once,
    /// without the columns at the sides that do not move with the content.
    /// Like [`Panorama::finish`], with the page only down to row `end` (and
    /// the fixed footer below it): for content that goes on empty.
    pub fn finish_until(self, end: u32) -> RgbaImage {
        let footer = if self.body_start.is_some() {
            self.trailing_still_rows().min(self.height / 4)
        } else {
            0
        };
        let frame_height = self.height;
        let image = self.finish();
        let (width, height) = (image.width() as usize, image.height() as usize);
        let end = end as usize;
        if height <= end + footer {
            return image;
        }
        let stride = width * 4;
        let raw = image.as_raw();
        // Empty rows look alike from frame to frame, as if they stood still:
        // footer rows that repeat a row of the content are empty rows.
        let band = (width / 10).min(60) * 4;
        let middle = |y: usize| &raw[y * stride + band..(y + 1) * stride - band];
        let seen: HashSet<&[u8]> = (end.saturating_sub(frame_height)..end)
            .map(middle)
            .collect();
        let repeated = (height - footer..height)
            .take_while(|&y| seen.contains(middle(y)))
            .count();
        let footer = footer - repeated;
        let mut pixels = raw[..end * stride].to_vec();
        pixels.extend_from_slice(&raw[(height - footer) * stride..]);
        RgbaImage::from_raw(width as u32, (end + footer) as u32, pixels).expect("whole rows")
    }

    pub fn finish(mut self) -> RgbaImage {
        let Some(start) = self.body_start else {
            return self.first;
        };
        let stride = self.stride();
        let footer = self.trailing_still_rows();
        let newest_top = self.frames.back().expect("never empty").top;
        self.decide(Some(newest_top + self.height - footer));
        let newest = &self.frames.back().expect("never empty").image;
        let mut pixels = self.first.as_raw()[..start * stride].to_vec();
        pixels.extend_from_slice(&self.body);
        // The rows below the decided ones, as the last frame shows them.
        let from = self.decided().saturating_sub(newest_top).min(self.height);
        pixels.extend_from_slice(&newest.as_raw()[from * stride..]);
        let rows = pixels.len() / stride;
        let rows = rows.min(MAX_PANORAMA_HEIGHT as usize);
        pixels.truncate(rows * stride);

        let mut image = RgbaImage::from_raw(self.width as u32, rows as u32, pixels)
            .expect("the panorama holds whole rows");
        super::fill_corners(&mut image);
        let (left, right) = self.content_columns(&image, start..start + self.body_rows());
        if (left, right) == (0, self.width) {
            image
        } else {
            image::imageops::crop_imm(&image, left as u32, 0, (right - left) as u32, rows as u32)
                .to_image()
        }
    }

    /// How far the content moved up from `before` to `now`, if the overlap
    /// really matches, and how many rows of it do.
    fn verified_shift(&self, before: &RgbaImage, now: &RgbaImage) -> Option<(usize, usize)> {
        let shift = find_shift(before, now)?;
        let stride = self.stride();
        let (a, b) = (now.as_raw(), before.as_raw());
        let overlap = self.height - shift;
        // Which columns move with the content, also judging by this pair.
        let mut columns = self.columns.clone();
        for r in 0..overlap {
            let (row_now, same_place) = (&a[r * stride..][..stride], &b[r * stride..][..stride]);
            if row_now == same_place {
                continue;
            }
            let moved = &b[(r + shift) * stride..][..stride];
            for (x, column) in columns.iter_mut().enumerate() {
                let pixel = &row_now[x * 4..x * 4 + 4];
                if pixel != &same_place[x * 4..x * 4 + 4] {
                    column.changed += 1;
                    column.followed += u32::from(pixel == &moved[x * 4..x * 4 + 4]);
                }
            }
        }
        let content: Vec<usize> = (0..self.width)
            .filter(|&x| columns[x].moves_with_content())
            .collect();
        // Rows that stand still (a header, blank space) say nothing here.
        let (mut compared, mut equal) = (0, 0);
        for r in 0..overlap {
            let (row_now, same_place) = (&a[r * stride..][..stride], &b[r * stride..][..stride]);
            if row_now == same_place {
                continue;
            }
            let moved = &b[(r + shift) * stride..][..stride];
            compared += 1;
            equal += usize::from(
                content
                    .iter()
                    .all(|&x| row_now[x * 4..x * 4 + 4] == moved[x * 4..x * 4 + 4]),
            );
        }
        (compared > 0 && equal * 100 >= compared * VERIFIED_HUNDREDTHS).then_some((shift, equal))
    }

    /// Updates what is known about the region's columns and rows from the
    /// pair `frames[index]` → `now`, `shift` apart.
    fn learn(&mut self, index: usize, now: &RgbaImage, shift: usize) {
        let stride = self.stride();
        let before = self.frames[index].image.as_raw();
        let a = now.as_raw();
        for r in 0..self.height {
            let row_now = &a[r * stride..][..stride];
            let row_same_place = &before[r * stride..][..stride];
            let row_moved =
                (r + shift < self.height).then(|| &before[(r + shift) * stride..][..stride]);
            let (mut same_place, mut moved_along) = (0, 0);
            for x in 0..self.width {
                let pixel = &row_now[x * 4..x * 4 + 4];
                let unchanged = pixel == &row_same_place[x * 4..x * 4 + 4];
                let along = row_moved.is_some_and(|m| pixel == &m[x * 4..x * 4 + 4]);
                same_place += usize::from(unchanged);
                moved_along += usize::from(along);
                if !unchanged && row_moved.is_some() {
                    self.columns[x].changed += 1;
                    self.columns[x].followed += u32::from(along);
                }
            }
            // A row that stays put while the content under it moves; at the
            // bottom, where nothing moved in from below yet, staying put is enough.
            let still = same_place * 100 >= self.width * 95
                && (row_moved.is_none() || moved_along * 10 < self.width * 9);
            self.still_rows[r] += u32::from(still);
            let moved = moved_along * 10 >= self.width * 9;
            let stayed = same_place * 100 >= self.width * 95;
            self.moving_rows[r] += u32::from(!stayed && moved);
            self.plain_rows[r] += u32::from(stayed && moved);
        }
        self.pairs += 1;
    }

    /// Row `r` of the region does not move with the content. A plain row
    /// (a header's empty part) looks the same either way; it only counts as
    /// moving once it was seen to.
    fn is_still_row(&self, r: usize) -> bool {
        let (still, moving) = (self.still_rows[r], self.moving_rows[r]);
        still > moving || (moving == 0 && self.plain_rows[r] > 0)
    }

    fn leading_still_rows(&self) -> usize {
        (0..self.height)
            .take_while(|&r| self.is_still_row(r))
            .count()
    }

    fn trailing_still_rows(&self) -> usize {
        (0..self.height)
            .rev()
            .take_while(|&r| self.is_still_row(r))
            .count()
            .min(self.height - self.leading_still_rows())
    }

    /// Decides the next rows of the page by vote: each one whose pixels are
    /// all seen alike at two heights of the region at least, and, up to
    /// `force`, also the others (with what most sightings say).
    fn decide(&mut self, force: Option<usize>) -> u32 {
        let Some(start) = self.body_start else {
            return 0;
        };
        let stride = self.stride();
        let content: Vec<bool> = self
            .columns
            .iter()
            .map(|c| c.moves_with_content())
            .collect();
        let (header, footer) = (start, self.trailing_still_rows());
        let mut added = 0;
        let mut row = vec![0u8; stride];
        loop {
            let y = self.decided();
            if y >= MAX_PANORAMA_HEIGHT as usize {
                break;
            }
            let forced = force.is_some_and(|until| y < until);
            // Where the frames show page row `y`, away from fixed rows; a row
            // that has to be decided now and was only seen where something
            // came to stand later (a header that sticks once scrolled) takes
            // those sightings.
            let all: Vec<(&Placed, usize)> = self
                .frames
                .iter()
                .filter(|f| y >= f.top && y - f.top < self.height)
                .map(|f| (f, y - f.top))
                .collect();
            let moving: Vec<_> = all
                .iter()
                .copied()
                .filter(|&(_, r)| !self.is_still_row(r))
                .collect();
            // Right under a fixed header or over a fixed footer, its shadow
            // or edge may lie on the content: those sightings only count
            // where there are no others.
            let clear: Vec<_> = moving
                .iter()
                .copied()
                .filter(|&(_, r)| r >= header + SHADOW && r + SHADOW < self.height - footer)
                .collect();
            let sightings = if !clear.is_empty() {
                clear
            } else if !moving.is_empty() {
                // Only seen in the shadow (rows right under the header in
                // the first frame): where it is furthest from it.
                let bottom = self.height - footer;
                let distance =
                    |r: usize| r.saturating_sub(header).min(bottom.saturating_sub(r + 1));
                let furthest = moving.iter().map(|&(_, r)| distance(r)).max();
                moving
                    .into_iter()
                    .filter(|&(_, r)| Some(distance(r)) == furthest)
                    .collect()
            } else if forced {
                all
            } else {
                moving
            };
            if sightings.is_empty() {
                break;
            }
            let mut heights: Vec<usize> = sightings.iter().map(|&(_, r)| r).collect();
            heights.sort_unstable();
            heights.dedup();
            let mut sure = true;
            let first = sighting_row(&sightings[0], stride);
            if sightings.iter().all(|s| sighting_row(s, stride) == first) {
                // All sightings alike: the usual case.
                row.copy_from_slice(first);
                sure = heights.len() >= 2;
            } else {
                for x in 0..self.width {
                    let (value, seen) = vote(&sightings, x, stride, header, self.height - footer);
                    sure &= seen >= 2 || !content[x];
                    row[x * 4..x * 4 + 4].copy_from_slice(&value);
                }
                // Columns that never changed are sure by themselves, but the
                // row as a whole needs a second sighting like any other.
                sure &= heights.len() >= 2;
            }
            if !sure && !forced {
                break;
            }
            self.body.extend_from_slice(&row);
            added += 1;
        }
        added
    }

    /// The columns to keep: without those at the sides that do not move with
    /// the content and are not plain (a scroll bar, a fixed sidebar).
    fn content_columns(&self, image: &RgbaImage, body: std::ops::Range<usize>) -> (usize, usize) {
        let stride = self.stride();
        let raw = image.as_raw();
        // Judged by the joined rows only: the last frame's own rows below
        // them may show the window's corners.
        let plain = |x: usize| {
            let Some(first) = body.clone().next() else {
                return true;
            };
            let first = &raw[first * stride + x * 4..][..4];
            body.clone()
                .all(|y| &raw[y * stride + x * 4..][..4] == first)
        };
        let colour = |x: usize| body.clone().next().map(|y| &raw[y * stride + x * 4..][..4]);
        let moving = |x: usize| self.columns[x].moves_with_content();
        let Some(first) = (0..self.width).find(|&x| moving(x)) else {
            return (0, self.width);
        };
        let last = (0..self.width)
            .rev()
            .find(|&x| moving(x))
            .expect("one moves");
        // Outwards from the content, keep only still columns of one plain
        // colour (its margin); a sidebar's text ends it, and so does the
        // sidebar's own background.
        let widen = |from: usize, step: fn(usize) -> Option<usize>| {
            let (mut edge, mut margin) = (from, None);
            while let Some(x) = step(edge).filter(|&x| x < self.width) {
                if self.columns[x].changed != 0
                    || !plain(x)
                    || margin.is_some_and(|m| Some(m) != colour(x))
                {
                    break;
                }
                margin = colour(x);
                edge = x;
            }
            edge
        };
        let left = widen(first, |x| x.checked_sub(1));
        let right = widen(last, |x| Some(x + 1)) + 1;
        (left, right)
    }
}

/// The row of a frame a sighting points at.
fn sighting_row<'a>(&(frame, r): &(&'a Placed, usize), stride: usize) -> &'a [u8] {
    &frame.image.as_raw()[r * stride..][..stride]
}

/// The value of pixel `x` most sightings agree on, and at how many different
/// heights of the region it was seen. Frames that were settled count double;
/// a tie goes to the sighting furthest from the edges of the moving part
/// (`top`..`bottom` of the region).
fn vote(
    sightings: &[(&Placed, usize)],
    x: usize,
    stride: usize,
    top: usize,
    bottom: usize,
) -> ([u8; 4], usize) {
    let pixel = |(f, r): &(&Placed, usize)| -> [u8; 4] {
        f.image.as_raw()[r * stride + x * 4..][..4]
            .try_into()
            .expect("four bytes")
    };
    let centrality = |r: usize| r.saturating_sub(top).min(bottom.saturating_sub(r + 1));
    let mut best: Option<([u8; 4], usize, u32, usize)> = None;
    for (i, sighting) in sightings.iter().enumerate() {
        let value = pixel(sighting);
        if sightings[..i].iter().any(|s| pixel(s) == value) {
            continue;
        }
        let agreeing: Vec<_> = sightings.iter().filter(|s| pixel(s) == value).collect();
        let mut heights: Vec<usize> = agreeing.iter().map(|(_, r)| *r).collect();
        heights.sort_unstable();
        heights.dedup();
        let weight: u32 = agreeing
            .iter()
            .map(|(f, _)| if f.settled { 2 } else { 1 })
            .sum();
        let central = agreeing
            .iter()
            .map(|(_, r)| centrality(*r))
            .max()
            .unwrap_or(0);
        let candidate = (value, heights.len(), weight, central);
        if best.is_none_or(|b| (candidate.1, candidate.2, candidate.3) > (b.1, b.2, b.3)) {
            best = Some(candidate);
        }
    }
    let (value, heights, _, _) = best.expect("at least one sighting");
    (value, heights)
}

/// A row of the columns that moved, hashed per stripe.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Row {
    stripes: [u64; STRIPES],
    /// All its pixels have the same colour.
    plain: bool,
}

impl Row {
    fn matching_stripes(&self, other: &Row) -> usize {
        self.stripes
            .iter()
            .zip(&other.stripes)
            .filter(|(a, b)| a == b)
            .count()
    }
}

/// How far the content moved up from `before` to `now`, judged by the
/// columns that changed and the rows between those that stayed in place.
pub(super) fn find_shift(before: &RgbaImage, now: &RgbaImage) -> Option<usize> {
    let columns = moving_columns(before, now);
    let rows_now = rows(now, &columns);
    let rows_before = rows(before, &columns);
    let height = rows_now.len();
    let top = rows_now
        .iter()
        .zip(&rows_before)
        .take_while(|(a, b)| a == b)
        .count();
    let bottom = rows_now
        .iter()
        .rev()
        .zip(rows_before.iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    let band = height.saturating_sub(top + bottom);
    let active = (0..STRIPES)
        .filter(|&s| rows_now.iter().any(|row| row.stripes[s] != 0))
        .count()
        .max(1);
    shift(&rows_now, &rows_before, top, band, active)
}

/// The columns (as ranges of x) in which `a` and `b` differ.
fn moving_columns(a: &RgbaImage, b: &RgbaImage) -> Vec<std::ops::Range<usize>> {
    let width = a.width() as usize;
    let stride = width * 4;
    let mut moving = vec![false; width];
    for (ra, rb) in a
        .as_raw()
        .chunks_exact(stride)
        .zip(b.as_raw().chunks_exact(stride))
    {
        if ra == rb {
            continue;
        }
        let (pa, pb) = (ra.as_chunks::<4>().0, rb.as_chunks::<4>().0);
        for (x, flag) in moving.iter_mut().enumerate() {
            *flag |= pa[x] != pb[x];
        }
    }
    let mut ranges: Vec<std::ops::Range<usize>> = Vec::new();
    for (x, _) in moving.iter().enumerate().filter(|(_, m)| **m) {
        match ranges.last_mut() {
            Some(range) if range.end == x => range.end = x + 1,
            _ => ranges.push(x..x + 1),
        }
    }
    ranges
}

/// The rows of `frame` over `columns`, split into stripes of equal width
/// (stripes without such columns hash to 0).
fn rows(frame: &RgbaImage, columns: &[std::ops::Range<usize>]) -> Vec<Row> {
    let width = frame.width() as usize;
    let stride = width * 4;
    let stripe = |s: usize| s * width / STRIPES..(s + 1) * width / STRIPES;
    frame
        .as_raw()
        .chunks_exact(stride)
        .map(|row| {
            let mut stripes = [0u64; STRIPES];
            let mut first: Option<&[u8]> = None;
            let mut plain = true;
            for (s, hash) in stripes.iter_mut().enumerate() {
                let bounds = stripe(s);
                for range in columns {
                    let (start, end) = (range.start.max(bounds.start), range.end.min(bounds.end));
                    if start >= end {
                        continue;
                    }
                    let bytes = &row[start * 4..end * 4];
                    *hash = mix(*hash, bytes);
                    let reference = *first.get_or_insert(&bytes[..4]);
                    plain &= bytes.as_chunks::<4>().0.iter().all(|p| p[..] == *reference);
                }
            }
            Row { stripes, plain }
        })
        .collect()
}

/// A quick, non-cryptographic hash, fast enough for every frame.
fn mix(mut hash: u64, bytes: &[u8]) -> u64 {
    let (words, rest) = bytes.as_chunks::<8>();
    for word in words {
        hash =
            (hash.rotate_left(5) ^ u64::from_le_bytes(*word)).wrapping_mul(0x517c_c1b7_2722_0a95);
    }
    for &byte in rest {
        hash = (hash.rotate_left(5) ^ u64::from(byte)).wrapping_mul(0x517c_c1b7_2722_0a95);
    }
    // Never 0, which marks a stripe without moving columns.
    hash | 1
}

/// How far the rows from `top` (`band` of them) moved up between `before`
/// and `now`: the shift whose overlap matches best. `active`
/// stripes take part.
fn shift(now: &[Row], before: &[Row], top: usize, band: usize, active: usize) -> Option<usize> {
    let min_overlap = MIN_OVERLAP.max(band / 8);
    // (shift, rows matching in full, overlap, of these not plain)
    let mut best: Option<(usize, usize, usize, usize)> = None;
    for shift in 1..band {
        let overlap = band - shift;
        if overlap < min_overlap {
            break;
        }
        let (mut matching, mut full, mut distinct) = (0, 0, 0);
        for (row, earlier) in now[top..top + overlap].iter().zip(&before[top + shift..]) {
            // Stripes without moving columns are 0 on both sides and match.
            let stripes = row.matching_stripes(earlier) - (STRIPES - active);
            matching += stripes;
            full += usize::from(stripes == active);
            distinct += usize::from(stripes == active && !row.plain);
        }
        // The largest share of rows matching in full wins, then the most
        // that are not plain: over a repeating grid with a little text, a
        // wrong small shift matches many grid rows but not the text.
        let better = best.is_none_or(|(_, best_full, best_overlap, most)| {
            let (share, best_share) = (full * best_overlap, best_full * overlap);
            share > best_share || (share == best_share && distinct > most)
        });
        if matching * 10 >= overlap * active * MATCHING_TENTHS
            && distinct >= MIN_DISTINCT_ROWS
            && better
        {
            best = Some((shift, full, overlap, distinct));
        }
    }
    best.map(|(shift, ..)| shift)
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    /// A page of `height` rows where every row looks different.
    fn page(width: u32, height: u32) -> RgbaImage {
        RgbaImage::from_fn(width, height, |x, y| {
            Rgba([(y % 251) as u8, (y / 251) as u8, (x * 7 % 256) as u8, 255])
        })
    }

    /// What a region of `height` rows shows of `page` scrolled down by
    /// `scroll`, with a fixed header and footer of `fixed` rows each.
    fn view(page: &RgbaImage, scroll: u32, height: u32, fixed: u32) -> RgbaImage {
        RgbaImage::from_fn(page.width(), height, |x, y| {
            if y < fixed {
                Rgba([255, 0, 0, 255])
            } else if y >= height - fixed {
                Rgba([0, 0, 255, if x % 2 == 0 { 255 } else { 254 }])
            } else {
                *page.get_pixel(x, scroll + y)
            }
        })
    }

    /// The first `height` rows of `page`.
    fn top_of(page: &RgbaImage, height: u32) -> RgbaImage {
        image::imageops::crop_imm(page, 0, 0, page.width(), height).to_image()
    }

    fn join(frames: impl IntoIterator<Item = RgbaImage>) -> RgbaImage {
        let mut frames = frames.into_iter();
        let mut panorama = Panorama::new(&frames.next().unwrap());
        for frame in frames {
            assert_ne!(panorama.push(&frame), Step::Lost);
        }
        panorama.finish()
    }

    #[test]
    fn scrolled_frames_join_into_the_page() {
        let page = page(20, 400);
        let mut panorama = Panorama::new(&view(&page, 0, 100, 0));
        assert_eq!(panorama.push(&view(&page, 0, 100, 0)), Step::Same);
        for scroll in [30, 70, 150, 230, 300] {
            assert_ne!(
                panorama.push(&view(&page, scroll, 100, 0)),
                Step::Lost,
                "scroll {scroll}"
            );
        }
        assert_eq!(panorama.finish(), page);
    }

    #[test]
    fn fixed_header_and_footer_appear_once() {
        let page = page(20, 400);
        let joined = join((0..=300).step_by(20).map(|s| view(&page, s, 100, 10)));
        // Header, the page from row 10 to 390 (where the last view ends), footer.
        assert_eq!(joined.height(), 10 + 380 + 10);
        assert_eq!(joined.get_pixel(0, 0).0, [255, 0, 0, 255]);
        for y in 10..390 {
            assert_eq!(joined.get_pixel(3, y), page.get_pixel(3, y), "row {y}");
        }
        assert_eq!(joined.get_pixel(0, 399).0, [0, 0, 255, 255]);
    }

    #[test]
    fn a_plain_header_stays_out_when_scrolled_in_small_steps() {
        let page = page(20, 400);
        // Shifts smaller than the header: its rows look the same moved or not.
        let joined = join((0..=300).step_by(3).map(|s| view(&page, s, 100, 10)));
        assert_eq!(joined.height(), 10 + 380 + 10);
        for y in 10..390 {
            assert_eq!(joined.get_pixel(3, y), page.get_pixel(3, y), "row {y}");
        }
    }

    #[test]
    fn a_still_sidebar_and_the_scroll_bar_are_cut_off() {
        let page = page(40, 400);
        // Columns 0–9: a sidebar with text and a background, then a white
        // margin of the page; the
        // last two: a scroll bar whose 60-row thumb moves with the page.
        let view = |scroll: u32| {
            RgbaImage::from_fn(40, 100, |x, y| {
                if x < 4 {
                    Rgba([(y * 2) as u8, 200, 10, 255])
                } else if x < 10 {
                    Rgba([230, 230, 250, 255])
                } else if x < 12 {
                    Rgba([255, 255, 255, 255])
                } else if x >= 38 {
                    let thumb = scroll * 100 / 400;
                    if (thumb..thumb + 60).contains(&y) {
                        Rgba([90, 90, 90, 255])
                    } else {
                        Rgba([240, 240, 240, 255])
                    }
                } else {
                    *page.get_pixel(x, scroll + y)
                }
            })
        };
        let joined = join((0..=300).step_by(25).map(view));
        // The page's white margin stays, the sidebar's background goes.
        let content = RgbaImage::from_fn(28, 400, |x, y| {
            if x < 2 {
                Rgba([255, 255, 255, 255])
            } else {
                *page.get_pixel(10 + x, y)
            }
        });
        assert_eq!(joined, content);
    }

    #[test]
    fn a_jump_without_overlap_is_lost_until_scrolled_back() {
        let page = page(20, 400);
        let mut panorama = Panorama::new(&view(&page, 0, 100, 0));
        assert_eq!(panorama.push(&view(&page, 200, 100, 0)), Step::Lost);
        // Back within reach, it goes on.
        assert_ne!(panorama.push(&view(&page, 50, 100, 0)), Step::Lost);
        assert_eq!(panorama.finish(), top_of(&page, 150));
    }

    #[test]
    fn continuous_scrolling_in_small_steps() {
        let page = page(20, 600);
        let joined = join((0..=500).step_by(3).map(|s| view(&page, s, 100, 0)));
        assert_eq!(joined, top_of(&page, 598));
    }

    #[test]
    fn big_steps_of_settled_frames() {
        let page = page(20, 600);
        // Each position captured twice, as after a mouse wheel notch.
        let frames = (0..=490)
            .step_by(70)
            .flat_map(|s| [view(&page, s, 100, 0), view(&page, s, 100, 0)]);
        assert_eq!(join(frames), top_of(&page, 590));
    }

    #[test]
    fn frames_caught_half_drawn_do_not_spoil_it() {
        let page = page(20, 600);
        // Every third frame shows the new position above row 60 and the old
        // one below, as when the screen is captured while being redrawn.
        let torn = |new: u32, old: u32| {
            let (top, bottom) = (view(&page, new, 100, 0), view(&page, old, 100, 0));
            RgbaImage::from_fn(20, 100, |x, y| {
                *if y < 60 { &top } else { &bottom }.get_pixel(x, y)
            })
        };
        let frames = (1..=60u32).map(|i| {
            if i % 3 == 0 {
                torn(i * 8, i * 8 - 8)
            } else {
                view(&page, i * 8, 100, 0)
            }
        });
        // A torn frame may be refused (Lost); the ones around it carry on.
        let mut panorama = Panorama::new(&view(&page, 0, 100, 0));
        for frame in frames.chain([view(&page, 480, 100, 0)]) {
            panorama.push(&frame);
        }
        let joined = panorama.finish();
        assert_eq!(joined, top_of(&page, 580));
    }

    #[test]
    fn rounded_window_corners_are_outvoted() {
        let page = page(40, 600);
        // Dark corners in the bottom three rows that stay where they are.
        let corner =
            |x: u32, y: u32| y >= 97 && !(3..37).contains(&x) && (x.min(39 - x) + (y - 97)) < 3;
        let view = |scroll: u32| {
            RgbaImage::from_fn(40, 100, |x, y| {
                if corner(x, y) {
                    Rgba([0, 0, 0, 255])
                } else {
                    *page.get_pixel(x, scroll + y)
                }
            })
        };
        let joined = join((0..=400).step_by(10).map(view));
        assert_eq!(joined.height(), 500);
        // Only the last frame's own bottom rows show them, as on the screen.
        for y in 0..497 {
            for x in 0..40 {
                assert_eq!(
                    joined.get_pixel(x, y),
                    page.get_pixel(x, y),
                    "pixel {x}, {y}"
                );
            }
        }
    }

    #[test]
    fn something_moving_on_its_own_is_not_lost() {
        let page = page(40, 400);
        // A spinner in the top left corner turns all the time.
        let view = |scroll: u32, turn: u8| {
            RgbaImage::from_fn(40, 100, |x, y| {
                if x < 2 && y < 2 {
                    Rgba([turn, turn, 0, 255])
                } else {
                    *page.get_pixel(x, scroll + y)
                }
            })
        };
        let mut panorama = Panorama::new(&view(0, 0));
        assert_eq!(panorama.push(&view(0, 1)), Step::Same);
        let mut turn = 2;
        for scroll in (10..=300).step_by(10) {
            turn += 1;
            assert_ne!(
                panorama.push(&view(scroll, turn)),
                Step::Lost,
                "scroll {scroll}"
            );
        }
        let joined = panorama.finish();
        assert_eq!(joined.height(), 400);
        for y in 2..400 {
            assert_eq!(joined.get_pixel(20, y), page.get_pixel(20, y), "row {y}");
        }
    }

    #[test]
    fn the_shadow_of_a_fixed_header_does_not_get_in() {
        let page = page(40, 600);
        // A header of 10 rows whose shadow darkens the 3 rows below it;
        // scrolled slowly at first, as when a scroll starts.
        let view = |scroll: u32| {
            RgbaImage::from_fn(40, 100, |x, y| {
                if y < 10 {
                    Rgba([255, 0, 0, if x % 2 == 0 { 255 } else { 254 }])
                } else {
                    let p = page.get_pixel(x, scroll + y).0;
                    if y < 13 {
                        Rgba([p[0] / 2, p[1] / 2, p[2] / 2, 255])
                    } else {
                        Rgba(p)
                    }
                }
            })
        };
        let scrolls = [
            0, 1, 2, 3, 5, 8, 12, 20, 40, 80, 120, 160, 200, 240, 280, 320, 360, 400, 440, 480, 500,
        ];
        let mut panorama = Panorama::new(&view(0));
        for &scroll in &scrolls[1..] {
            let step = panorama.push(&view(scroll));
            assert_ne!(step, Step::Lost, "scroll {scroll}");
        }
        let joined = panorama.finish();
        assert_eq!(joined.height(), 600);
        for y in 13..587 {
            for x in 0..40 {
                assert_eq!(
                    joined.get_pixel(x, y),
                    page.get_pixel(x, y),
                    "pixel {x}, {y}"
                );
            }
        }
    }
}
