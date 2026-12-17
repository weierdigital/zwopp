//! Auto-scroll for panoramas: turns the mouse wheel over the region by
//! itself, waits until the content stands still, measures how far it moved
//! and adapts the next step, so neighbouring frames always overlap.
//!
//! Content that only goes down is joined by [`Panorama`], as when scrolled
//! by hand, so the user can take over at any time and go on. Content that
//! also goes sideways is scanned like a lawn mower – to the left edge, along
//! a row to the right, a step down, back to the left – and joined by
//! [`Mosaic`] at the measured places, so rows that do not quite line up are
//! put right. The platform turns the wheel (see [`Driver`]).

use std::borrow::Cow;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use image::RgbaImage;

use super::panorama::find_shift;
use super::{Mosaic, Panorama, Step};
use crate::Result;
use crate::capture::Region;

/// One notch of a mouse wheel, in wheel units.
pub const NOTCH: i32 = 120;
/// The smallest and largest step, in wheel units.
const MIN_AMOUNT: i32 = 20;
const MAX_AMOUNT: i32 = 40 * NOTCH;
/// How far a step should move the content: this share of the region (in
/// hundredths), so the next frame overlaps by about half.
const TARGET_HUNDREDTHS: usize = 45;
/// After turning the wheel: a first pause, then frames this often until two
/// in a row hardly differ from the one before, or the longest wait is over.
const FIRST_WAIT: Duration = Duration::from_millis(60);
const POLL: Duration = Duration::from_millis(25);
const LONGEST_WAIT: Duration = Duration::from_millis(2000);
/// Steps in a row that move nothing before an edge counts as reached.
const STILL_AT_EDGE: u32 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Axis {
    Vertical,
    Horizontal,
}

impl Axis {
    fn index(self) -> usize {
        match self {
            Axis::Vertical => 0,
            Axis::Horizontal => 1,
        }
    }
}

/// What auto-scroll needs from the platform.
pub trait Driver {
    /// The region as it is now.
    fn capture(&mut self) -> Result<RgbaImage>;
    /// Turns the wheel over the region by `amount` wheel units ([`NOTCH`]
    /// per notch); positive goes down or to the right in the content.
    fn scroll(&mut self, axis: Axis, amount: i32);
    /// The recording is to end now (Done or cancel).
    fn stopped(&mut self) -> bool;
    /// The user moved the mouse to take over.
    fn taken_over(&mut self) -> bool;
    /// The size joined so far.
    fn progress(&mut self, width: u32, height: u32);
    /// Waits while the content scrolls.
    fn wait(&mut self, time: Duration) {
        std::thread::sleep(time);
    }
    /// Where the mouse pointer rests in the region, if it is there.
    fn pointer(&self) -> Option<(u32, u32)> {
        None
    }
}

/// Auto-scroll works on this platform (Windows for now; elsewhere the user
/// scrolls by hand).
pub fn supported() -> bool {
    cfg!(windows)
}

/// Scrolls a region of the screen with the real mouse wheel. The pointer is
/// put in the middle of the region, where the wheel reaches the content;
/// moving the mouse takes over. [`Screen::restore`] puts the pointer back.
pub struct Screen<'a, P: FnMut(u32, u32)> {
    region: &'a Region,
    stop: &'a AtomicBool,
    point: (i32, i32),
    home: Option<(i32, i32)>,
    taken: bool,
    progress: P,
}

impl<'a, P: FnMut(u32, u32)> Screen<'a, P> {
    pub fn new(region: &'a Region, stop: &'a AtomicBool, progress: P) -> Self {
        let rect = region.rect();
        let point = (
            rect.x + rect.width as i32 / 2,
            rect.y + rect.height as i32 / 2,
        );
        let home = input::cursor();
        input::move_cursor(point);
        Self {
            region,
            stop,
            point,
            home,
            taken: false,
            progress,
        }
    }

    /// Puts the pointer back where it was, unless the user moved it.
    pub fn restore(&mut self) {
        if let (false, Some(home)) = (self.taken, self.home) {
            input::move_cursor(home);
        }
    }
}

impl<P: FnMut(u32, u32)> Driver for Screen<'_, P> {
    fn capture(&mut self) -> Result<RgbaImage> {
        self.region.capture()
    }

    fn scroll(&mut self, axis: Axis, amount: i32) {
        input::wheel(axis, amount);
    }

    fn stopped(&mut self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }

    fn taken_over(&mut self) -> bool {
        let (x, y) = self.point;
        self.taken |=
            input::cursor().is_some_and(|(cx, cy)| cx.abs_diff(x) > 2 || cy.abs_diff(y) > 2);
        self.taken
    }

    fn progress(&mut self, width: u32, height: u32) {
        (self.progress)(width, height);
    }

    fn pointer(&self) -> Option<(u32, u32)> {
        let rect = self.region.rect();
        Some((
            (self.point.0 - rect.x) as u32,
            (self.point.1 - rect.y) as u32,
        ))
    }
}

#[cfg(windows)]
mod input {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        INPUT, INPUT_0, INPUT_MOUSE, MOUSEEVENTF_HWHEEL, MOUSEEVENTF_WHEEL, MOUSEINPUT, SendInput,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetCursorPos, SetCursorPos};

    use super::Axis;

    /// Turns the wheel of the mouse under the pointer.
    pub fn wheel(axis: Axis, amount: i32) {
        // The vertical wheel counts away from the user (up) as positive.
        let (flags, data) = match axis {
            Axis::Vertical => (MOUSEEVENTF_WHEEL, -amount),
            Axis::Horizontal => (MOUSEEVENTF_HWHEEL, amount),
        };
        let input = INPUT {
            r#type: INPUT_MOUSE,
            Anonymous: INPUT_0 {
                mi: MOUSEINPUT {
                    dx: 0,
                    dy: 0,
                    mouseData: data as u32,
                    dwFlags: flags,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        };
        // SAFETY: one fully initialised INPUT, with its size.
        unsafe { SendInput(1, &input, size_of::<INPUT>() as i32) };
    }

    pub fn cursor() -> Option<(i32, i32)> {
        let mut point = POINT { x: 0, y: 0 };
        // SAFETY: GetCursorPos writes into the POINT it is given.
        (unsafe { GetCursorPos(&mut point) } != 0).then_some((point.x, point.y))
    }

    pub fn move_cursor((x, y): (i32, i32)) {
        // SAFETY: SetCursorPos only takes coordinates.
        unsafe { SetCursorPos(x, y) };
    }
}

#[cfg(not(windows))]
mod input {
    use super::Axis;

    pub fn wheel(_axis: Axis, _amount: i32) {}

    pub fn cursor() -> Option<(i32, i32)> {
        None
    }

    pub fn move_cursor(_point: (i32, i32)) {}
}

/// How auto-scroll ended.
pub enum Outcome {
    /// Everything scrolled through, or stopped: the image.
    Done(RgbaImage),
    /// To go on by hand: the content does not scroll by itself, or the user
    /// took over while it went down.
    Manual(Panorama),
}

/// What a step did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Moved {
    By(usize),
    Nothing,
    /// Too far for an overlap; scrolled back to where it was.
    TooFar,
    /// Too far, and not back where it was either.
    Lost,
    Stopped,
    TakenOver,
    Full,
}

/// How a scan along one axis ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Edge {
    Reached,
    Ended(Moved),
}

/// Scrolls the region through by itself.
pub fn run(driver: &mut impl Driver) -> Result<Outcome> {
    let first = driver.capture()?;
    let mut scan = Scan {
        driver,
        last: first.clone(),
        amount: [NOTCH; 2],
        panorama: None,
        full: false,
    };
    // Sideways first: most content only goes down, and the frames of this
    // step show whether it goes sideways too.
    match scan.step(Axis::Horizontal, true)? {
        Moved::By(shift) => scan.grid(&first, shift),
        Moved::TooFar => scan.grid(&first, 0),
        Moved::Stopped | Moved::Lost => Ok(Outcome::Done(first)),
        Moved::TakenOver => Ok(Outcome::Manual(Panorama::new(&first))),
        Moved::Nothing | Moved::Full => scan.down(&first),
    }
}

struct Scan<'a, D: Driver> {
    driver: &'a mut D,
    /// The last frame that stood still.
    last: RgbaImage,
    /// The next step per axis, in wheel units.
    amount: [i32; 2],
    /// While going down: gets every frame, also those of the scrolling.
    panorama: Option<Panorama>,
    full: bool,
}

impl<D: Driver> Scan<'_, D> {
    /// Content that only goes down.
    fn down(&mut self, first: &RgbaImage) -> Result<Outcome> {
        let mut panorama = Panorama::new(first);
        panorama.push(&self.last);
        self.panorama = Some(panorama);
        let mut moved_any = false;
        let edge = self.along(Axis::Vertical, true, |scan, shift| {
            moved_any |= shift > 0;
            let height = scan.panorama.as_ref().map_or(0, Panorama::height);
            let width = scan.last.width();
            scan.driver.progress(width, height);
            true
        })?;
        let panorama = self.panorama.take().expect("set above");
        Ok(match edge {
            Edge::Ended(Moved::TakenOver) => Outcome::Manual(panorama),
            // The wheel did nothing here: perhaps it scrolls by hand.
            Edge::Reached if !moved_any => Outcome::Manual(panorama),
            _ => Outcome::Done(panorama.finish()),
        })
    }

    /// Content that also goes sideways, `shift` already scrolled right from
    /// `first` to the last frame.
    fn grid(&mut self, first: &RgbaImage, shift: usize) -> Result<Outcome> {
        let mut mosaic = Mosaic::new(first);
        if let Some((x, y)) = self.driver.pointer() {
            mosaic.set_pointer(x, y);
        }
        if shift > 0 {
            mosaic.push(&self.last, shift as i64, 0);
        }
        let mut place = |scan: &mut Self, axis: Axis, forward: bool, shift: usize| {
            let delta = if forward {
                shift as i64
            } else {
                -(shift as i64)
            };
            let (dx, dy) = match axis {
                Axis::Horizontal => (delta, 0),
                Axis::Vertical => (0, delta),
            };
            let fits = mosaic.push(&scan.last, dx, dy);
            let (width, height) = mosaic.size();
            scan.driver.progress(width, height);
            fits
        };
        // To the left edge first, so every row starts there.
        let mut forward = false;
        loop {
            match self.along(Axis::Horizontal, forward, |scan, shift| {
                place(scan, Axis::Horizontal, forward, shift)
            })? {
                Edge::Reached => {}
                Edge::Ended(_) => break,
            }
            if forward {
                // A row is done: one step down to the next.
                if self.next_row(&mut place)?.is_some() {
                    break;
                }
            }
            forward = !forward;
        }
        Ok(Outcome::Done(mosaic.finish()))
    }

    /// One step down between two rows; `Some` if the scan ends here.
    fn next_row(
        &mut self,
        place: &mut impl FnMut(&mut Self, Axis, bool, usize) -> bool,
    ) -> Result<Option<Moved>> {
        let mut idle = 0;
        loop {
            match self.step(Axis::Vertical, true)? {
                Moved::By(shift) => {
                    return Ok((!place(self, Axis::Vertical, true, shift)).then_some(Moved::Full));
                }
                Moved::Nothing => {
                    idle += 1;
                    if idle >= STILL_AT_EDGE {
                        return Ok(Some(Moved::Nothing));
                    }
                }
                Moved::TooFar => {}
                other => return Ok(Some(other)),
            }
        }
    }

    /// Steps along `axis` until the edge; `placed` gets each shift and says
    /// whether it still fits.
    fn along(
        &mut self,
        axis: Axis,
        forward: bool,
        mut placed: impl FnMut(&mut Self, usize) -> bool,
    ) -> Result<Edge> {
        let mut idle = 0;
        loop {
            match self.step(axis, forward)? {
                Moved::By(shift) => {
                    idle = 0;
                    if !placed(self, shift) {
                        return Ok(Edge::Ended(Moved::Full));
                    }
                }
                Moved::Nothing => {
                    idle += 1;
                    if idle >= STILL_AT_EDGE {
                        return Ok(Edge::Reached);
                    }
                }
                Moved::TooFar => {}
                other => return Ok(Edge::Ended(other)),
            }
        }
    }

    /// Turns the wheel once and measures what it did.
    fn step(&mut self, axis: Axis, forward: bool) -> Result<Moved> {
        if self.driver.stopped() {
            return Ok(Moved::Stopped);
        }
        if self.driver.taken_over() {
            return Ok(Moved::TakenOver);
        }
        let i = axis.index();
        let amount = self.amount[i];
        let signed = if forward { amount } else { -amount };
        self.driver.scroll(axis, signed);
        let now = self.settle()?;
        if self.full {
            return Ok(Moved::Full);
        }
        match measure(&self.last, &now, axis, forward) {
            Some(0) => {
                self.last = now;
                // Some apps only scroll by whole notches.
                if amount < NOTCH {
                    self.amount[i] = NOTCH;
                }
                Ok(Moved::Nothing)
            }
            Some(shift) => {
                let size = match axis {
                    Axis::Vertical => now.height(),
                    Axis::Horizontal => now.width(),
                } as usize;
                let target = size * TARGET_HUNDREDTHS / 100;
                let next = (target as i64 * i64::from(amount) / shift as i64) as i32;
                self.amount[i] = next.clamp(MIN_AMOUNT, MAX_AMOUNT);
                self.last = now;
                Ok(Moved::By(shift))
            }
            None => {
                // Too far at once: back, and smaller steps from now on.
                self.driver.scroll(axis, -signed);
                let back = self.settle()?;
                if measure(&self.last, &back, axis, forward) != Some(0) {
                    return Ok(Moved::Lost);
                }
                self.last = back;
                self.amount[i] = (amount / 3).max(MIN_AMOUNT);
                Ok(Moved::TooFar)
            }
        }
    }

    /// Frames until the content stands still; the last one.
    fn settle(&mut self) -> Result<RgbaImage> {
        self.driver.wait(FIRST_WAIT);
        let start = Instant::now();
        let mut previous = self.capture()?;
        let mut calm = 0;
        while calm < 2 && start.elapsed() < LONGEST_WAIT {
            self.driver.wait(POLL);
            let frame = self.capture()?;
            calm = if barely_differs(&previous, &frame) {
                calm + 1
            } else {
                0
            };
            previous = frame;
        }
        Ok(previous)
    }

    fn capture(&mut self) -> Result<RgbaImage> {
        let frame = self.driver.capture()?;
        if let Some(panorama) = &mut self.panorama
            && panorama.push(&frame) == Step::Full
        {
            self.full = true;
        }
        Ok(frame)
    }
}

/// How far the content moved from `before` to `now` along `axis`, forward
/// (down, right) or back; 0 if it stands still, `None` if no overlap fits.
fn measure(before: &RgbaImage, now: &RgbaImage, axis: Axis, forward: bool) -> Option<usize> {
    if barely_differs(before, now) {
        return Some(0);
    }
    let (before, now): (Cow<RgbaImage>, Cow<RgbaImage>) = match axis {
        Axis::Vertical => (Cow::Borrowed(before), Cow::Borrowed(now)),
        Axis::Horizontal => (Cow::Owned(transpose(before)), Cow::Owned(transpose(now))),
    };
    if forward {
        find_shift(&before, &now)
    } else {
        find_shift(&now, &before)
    }
}

/// Mirrored at the diagonal: columns become rows.
fn transpose(image: &RgbaImage) -> RgbaImage {
    RgbaImage::from_fn(image.height(), image.width(), |x, y| *image.get_pixel(y, x))
}

/// At most a twentieth of the rows differ (a blinking caret, a spinner).
fn barely_differs(a: &RgbaImage, b: &RgbaImage) -> bool {
    if a.dimensions() != b.dimensions() {
        return false;
    }
    let stride = a.width() as usize * 4;
    let differing = a
        .as_raw()
        .chunks_exact(stride)
        .zip(b.as_raw().chunks_exact(stride))
        .filter(|(x, y)| x != y)
        .count();
    differing * 20 <= a.height() as usize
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
    use image::Rgba;

    /// A page in a window: the wheel moves the view, with limits at the
    /// page's edges, like a browser does (`per_unit` pixels per wheel unit,
    /// in hundredths).
    struct Window {
        page: RgbaImage,
        view: (u32, u32),
        x: i64,
        y: i64,
        per_unit: i64,
        scrolls: usize,
    }

    impl Window {
        fn new(page: RgbaImage, view: (u32, u32), per_unit: i64) -> Self {
            Self {
                page,
                view,
                x: 0,
                y: 0,
                per_unit,
                scrolls: 0,
            }
        }
    }

    impl Driver for Window {
        fn capture(&mut self) -> Result<RgbaImage> {
            Ok(image::imageops::crop_imm(
                &self.page,
                self.x as u32,
                self.y as u32,
                self.view.0,
                self.view.1,
            )
            .to_image())
        }

        fn scroll(&mut self, axis: Axis, amount: i32) {
            self.scrolls += 1;
            let by = i64::from(amount) * self.per_unit / 100;
            match axis {
                Axis::Vertical => {
                    self.y = (self.y + by).clamp(0, i64::from(self.page.height() - self.view.1));
                }
                Axis::Horizontal => {
                    self.x = (self.x + by).clamp(0, i64::from(self.page.width() - self.view.0));
                }
            }
        }

        fn stopped(&mut self) -> bool {
            self.scrolls > 500
        }

        fn taken_over(&mut self) -> bool {
            false
        }

        fn progress(&mut self, _: u32, _: u32) {}

        fn wait(&mut self, _: Duration) {}
    }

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

    fn done(outcome: Outcome) -> RgbaImage {
        match outcome {
            Outcome::Done(image) => image,
            Outcome::Manual(_) => panic!("expected to be done by itself"),
        }
    }

    #[test]
    fn a_long_page_is_scrolled_down_to_its_end() {
        let page = page(120, 2000);
        // 100 px per notch.
        let mut window = Window::new(page.clone(), (120, 150), 83);
        assert_same(&done(run(&mut window).unwrap()), &page);
    }

    #[test]
    fn steps_that_go_too_far_are_made_smaller() {
        let page = page(120, 3000);
        // 600 px per notch: four times the region.
        let mut window = Window::new(page.clone(), (120, 150), 500);
        assert_same(&done(run(&mut window).unwrap()), &page);
    }

    #[test]
    fn a_wide_and_long_page_is_scanned_row_by_row() {
        let page = page(700, 500);
        // From the middle, so it first goes to the left edge.
        let mut window = Window::new(page.clone(), (160, 120), 60);
        window.x = 230;
        assert_same(&done(run(&mut window).unwrap()), &page);
    }

    #[test]
    fn a_page_that_does_not_scroll_is_left_to_the_user() {
        let page = page(100, 80);
        let mut window = Window::new(page, (100, 80), 80);
        assert!(matches!(run(&mut window).unwrap(), Outcome::Manual(_)));
    }
}
