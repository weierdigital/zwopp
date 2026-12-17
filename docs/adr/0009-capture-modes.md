# ADR 0009: Capture modes – panorama and GIF

- Status: accepted
- Date: 2026-11-03

## Context

Besides still screenshots, users want long pages in one image (scrolling capture) and
short click sequences as GIFs to send around, later also video. All of them start the
same way: pick an area of the screen.

## Decision

1. **One overlay, several modes.** The capture overlay gets a mode bar at the bottom
   (screenshot, panorama, GIF; video disabled as "coming soon"), switched with a click,
   ←/→ or Tab. The area is selected the same way in every mode; the mode stays for the
   next capture.
2. **Recordings capture the live screen.** For panorama and GIF the frozen frame only
   serves to pick the area. Then the overlays hide and `recording.rs` captures that area
   of its monitor (`capture::Region`) again and again, 20 times a second for a panorama,
   15 for a GIF. A dashed frame (click-through) and a bar with progress, **Done** and
   cancel sit outside the area; on Windows they are also excluded from captures. The
   capture hotkey ends a recording too.
3. **Panorama stitching** (`record::Panorama`) takes every frame, also those caught
   while the app scrolls smoothly or repaints. A new frame is placed against the last
   three: the shift is found in the columns that changed, hashing each row in 16
   vertical stripes so a scroll bar's thumb only spoils its own stripe (at least 80 % of
   the stripes in the overlap match, preferring the shift with the most fully matching
   rows that are not one plain colour), and then checked pixel by pixel in the columns
   that move with the content (90 % of the overlap's rows). Where the references
   disagree, the place most rows support wins, so a frame caught half drawn is refused
   or outvoted instead of breaking the chain. Every row of the page is then seen at
   several heights of the area; each pixel takes the value most sightings agree on, and
   a row is joined for good once it was seen alike at two heights, or when it scrolls
   out of sight (best guess). Things that do not move with the content – a window's
   rounded corner, a floating button, a spinner – are outvoted that way. Sightings in the 12 rows
   next to a fixed header or footer, where its shadow or edge may lie on the content,
   only count where there are no others, and then the one furthest from it. Rows of the
   area that never move with the content are a fixed header or footer and appear once;
   columns at the sides that do not (a scroll bar, a fixed sidebar) are cut off, a plain
   margin of the page next to the content stays. The bar only says "scrolled too far"
   after four refused frames in a row. Only scrolling down; up to 30 000 px. Where a row
   at the top or bottom is plain inside, its ends take that colour, so a window's rounded
   corners do not show at the corners of the image.
7. **Auto-scroll is the default** (`record::autoscroll`, Windows for now; elsewhere the
   user scrolls by hand as before). The pointer is put in the middle of the area and the
   wheel turned with `SendInput`; after each step Zwopp waits until two frames in a row
   hardly differ, measures the shift and sizes the next step to move about 45 % of the
   area. A step without an overlap is undone and the steps get smaller; two steps that
   move nothing mean the edge. A first step sideways shows the direction: content that
   only goes down is joined by `Panorama` from every frame, so moving the mouse hands
   over to scrolling by hand without a seam; content that also goes sideways is scanned
   like a lawn mower (to the left edge, a row to the right, a step down, back) and joined
   by `record::Mosaic` at the measured places, each pixel from the frame where it lies
   furthest from the edges and away from the pointer's row and column (hover effects).
   Rows and columns that stay while the content moves (fixed header, sidebar, scroll
   bars) are left out there, up to 30 000 px a side. Moving the mouse ends it. The
   pointer goes back where it was.
8. **Content that never ends** (a spreadsheet's empty cells, in any app): after each step
   forward Zwopp looks for something new in the rows that came in – a row not in the
   frame before and not repeated among them, judged without a band of 60 px (at most a
   tenth) at each side, where row numbers and scroll bars change. A whole region without
   anything new ends that direction, and the image is cut 32 px after the last content.
   A step into nothing new at all ends that direction too; its frame is still added
   where the shift is certain (the empty end of the last cells), not where a repeating
   grid leaves it open. Empty rows look alike from frame to frame as if they stood still,
   so rows at the bottom that repeat a row of the content are not kept as a footer. In the grid scan every row starts at the left
   edge and goes right until its end or until it turns empty, so data that gets wider
   further down is not missed; it goes back without looking, and rows without anything
   new for a whole region end the scan. Where a row stopped earlier than the rows below
   it (data that gets wider further down), the rest of it goes on with the pixel to its
   left, so the lines of the empty cells go on. The step down to the next row starts
   elsewhere than the frame added last, so which rows stay in place (a scroll bar) is
   learned from that step itself. Where the first step sideways only shows empty
   cells, Zwopp goes back and only scrolls down. The shift between two frames is the one
   whose overlap matches in the largest share of rows (not the most rows), so a few lines
   of text over a repeating grid are not placed one grid row off.
4. **GIFs** (`record::GifRecorder`, `gif` crate): each frame stores only the rectangle
   that changed, identical frames lengthen the previous one; encoding runs on its own
   thread and frames that do not fit into its queue are skipped. The mouse pointer is
   drawn in, clicks as a yellow ring for 0.3 s (Windows; the buttons are checked every
   10 ms, since a click is shorter than the time between frames). Up to 60 s.
6. **The main window hides during a recording**, also where it could stay out of the
   capture: it would be in the way of scrolling and clicking.
5. **Library:** a recording is an item with `animation.gif` next to `original.png` (its
   first frame, used for thumbnails and dimensions), `animated` in `item.json` and the
   index (schema 4). Export, drag and copy hand over the GIF; copying puts the file on the
   clipboard (Windows `CF_HDROP`), since a GIF as an image would lose its animation.
   Editing GIFs is out of scope for now; the editor stays for still images.

## Consequences

- Recordings cover one monitor (the one under the centre of the area).
- A panorama is a normal still image afterwards and can be annotated like any screenshot.
- Open points are in PLAN.md, section 5.0 (auto-scroll, editing GIFs, video, per-mode
  hotkeys).
