# Changelog

All notable changes to Zwopp. The release workflow takes the notes of a version
from its section here, so each release starts with a `## <version>` heading. A picture
on a line of its own (`![…](docs/media/…)`) shows on the release page; the update
offer in the app leaves it out.

## Unreleased

### Panorama

- **Scrolls by itself (Windows):** after you select the area, Zwopp scrolls it to the end
  on its own, in steps that always overlap. Content wider and longer than the area – a
  big table, a map, a diagram – is scanned row by row like a lawn mower and joined into
  one image; content that only goes sideways works too. In a spreadsheet, in any app, it
  stops a little after the last filled cells instead of running through the endless empty
  ones. Move the mouse to take over.
- **Reliable at any scrolling speed:** Zwopp now uses every frame, also while a page
  scrolls smoothly, and checks each join pixel by pixel. Fast scrolling, continuous
  scrolling and pages with a spinner or blinking cursor no longer get lost, and rows are
  no longer doubled or missing at the seams.
- **No stray pixels:** rounded window corners, floating buttons and a header that only
  sticks once scrolled no longer show up in the middle of the image; a fixed sidebar and
  the scroll bar are cut off.

## 1.6.0

Crop and extend a screenshot right at its frame, like in a paint program.

### Editor

- **Crop and extend like in a paint program:** drag the small squares on the dashed frame
  around the screenshot. An edge pulled inwards cuts that part off, an edge pulled
  outwards adds transparent space; the image itself is never scaled. Documents saved with
  this version use format version 4, which Zwopp 1.5.0 and older cannot edit.

### General

- Security update of the library `serde_json` (RUSTSEC-2026-0649), and updated libraries
  throughout.

## 1.5.0

One top bar for every view, and Zwopp has a new home: github.com/weierdigital/zwopp.

**Coming from 1.4.1 or earlier?** Those versions look for updates at the old address and
won't find this one. Download 1.5.0 once from the
[Releases](https://github.com/weierdigital/zwopp/releases) page; from then on updates
arrive in the app again.

### Navigation

- **Library**, **Editor** and **Screenshot** stay at the same place when you switch
  views, instead of moving: the bar is the first thing at the top of every view, and
  **Screenshot** (with its delay ▾) sits right next to it everywhere, also in the library.
- Light/dark and the settings are at the top right of every view, also in the editor; the
  middle of the bar holds what the view offers (the editor's tools, the library's count).

### General

- Zwopp moved to [github.com/weierdigital/zwopp](https://github.com/weierdigital/zwopp)
  and its website to [weier.digital/zwopp](https://weier.digital/zwopp/). Updates,
  *Report a problem* and all links in the app and the docs point there.
- Security updates of the libraries `url` (RUSTSEC-2026-0592) and `cookie`
  (RUSTSEC-2026-0594).

## 1.4.1

Library, editor and a new screenshot are one click away from everywhere, new versions are
offered more quietly, and AI agents use the command line only.

### Navigation

- Every view of the window – library, editor, settings and *Report a problem* – has
  **Library** and **Editor** at the top, and outside the library **Screenshot**. **Editor**
  opens the screenshot you edited last, or the newest one.

### Command line and AI agents

- The MCP server (`zwopp mcp`) is removed again, with its part of the settings. AI agents
  run Zwopp's command line – Claude Code through the skill – and Zwopp opens no network
  port and sends nothing anywhere. Agents without a terminal cannot use Zwopp for now.

### General

- A new version is offered in a small card in the corner of the library instead of a
  banner, and the settings button shows a dot; in the settings, *Check for updates*
  turns into *Install Zwopp x.y* when it finds one.

## 1.4.0

AI agents and scripts take and find screenshots, the whole library can be exported, a
short setup welcomes you on the first start, and Zwopp has a new logo.

### Command line and AI agents

- `zwopp capture` takes a screenshot without the overlay – a monitor, a window by its
  title or application, the focused window or a rectangle – and saves it to the library;
  `zwopp list`, `show`, `export`, `windows`, `monitors` and `open` go with it.
- AI agents take screenshots, find and look at them in your library, export or tag them,
  and open one in the editor for you. *Settings › AI agents and command line*: **Install
  skill** for Claude Code, or connect any other agent through MCP (`zwopp mcp`).
- The settings also show, for Windows, macOS and Linux, the command that makes `zwopp`
  available in the terminal.
- The library shows screenshots added this way when its window comes back into view.

### Library

- Export everything (*Settings › Library*, or `zwopp export-library`): a folder any
  software understands – every image with a readable name and its title, tags, date and
  favorite as XMP metadata, plus `screenshots.json`, `screenshots.csv` and a README.

### Capture

- The capture's mode bar has **Library** and **Editor** (the newest screenshot), so one
  hotkey reaches the whole app.

### First start

- A short setup on the first start: language, capture hotkey and *Start at login*.
- The hotkey cannot take keys you need elsewhere (typing, Ctrl+C/V/S and other app
  shortcuts, Alt+Tab, the Windows key …); the reason is shown.
- On Windows, the Print key can be taken over from the Snipping Tool (and given back).

### General

- A new logo and app icon; on macOS the menu bar shows a one-colour icon that follows
  light and dark mode.

## 1.3.1

The first update that arrives through Zwopp itself.

### Library

- Apps from the Microsoft Store (e.g. Notepad) appear under their name instead of their
  full program path; screenshots taken before are renamed on the first start.

### General

- The update offer shows the release notes under "What's new?".

## 1.3.0

Zwopp now offers new versions itself and helps to report a problem. This version has to
be installed by hand once; from here on, updates are one click.

### General

- Updates on request: Zwopp looks for a new version now and then and offers it above the
  library and in the tray menu; one click installs it, nothing happens by itself.
  *Settings › General › Updates* shows the version and looks for updates on request.
  This version has to be installed by hand once; later ones come this way.
- Report a problem (tray menu, settings): Zwopp shows what it would add – version, system,
  the last lines of its new log file without your user name – and opens a filled-in bug
  or idea form on GitHub, where you check and submit it. Or copy the details.

## 1.2.0

Panorama and GIF recordings join the screenshot, the editor gets a guided tool rail, and
Zwopp can start at login and wait in the tray at almost no cost. Existing libraries are
updated on the first start.

### Easier to start with

- The editor's tools are in a rail on the left, in eight families; each shows the tool
  used last, the triangle in its corner the others. Every tool keeps its key.
- The top bar shows colour and size; the rest of a tool's options is under **More**.
  Copy, paste, delete, blocks and stacking are in a right-click menu, export and dragging
  under **Share**. The layers panel starts closed.
- One-time tips explain useful things when they help; a dot points out tools not tried
  yet. Settings: show every tool on its own, show tips again.
- The library's delay moved into the menu of **New screenshot**; the settings are grouped
  in cards.

### Capture

- Capture modes, switched in a bar at the bottom of the screen or with ←/→: screenshot,
  panorama and GIF.
- Panorama: select an area and scroll down in it; Zwopp joins it into one tall image.
- GIF: record short click sequences with the mouse pointer and clicks; copy, drag or
  export the GIF to send it.

### General

- Light and dark appearance, or like the system: in the settings and with ☀️/🌙 in the
  library.
- A new, simpler app icon: two corners of a selection.
- Start at login (Settings › General): Zwopp waits in the tray, without a window.
- Lighter in the background: a closed window frees its memory after two minutes, the
  capture overlays load only their own code. Starting Zwopp again brings the running one
  to the front.

### Editor

- Pen (P) for freehand lines.
- Fill bucket (F): fills an area of similar colour.
- Magic wand (W): picks an area of similar colour to delete it, or keeps only it to cut
  out an object with a transparent background.

## 1.1.0

The library gets a sidebar for browsing, the editor stamps for step-by-step instructions.
Existing libraries are updated on the first start; screenshots taken before keep no
application.

### Library

- Sidebar with search, all screenshots, favorites, the last 7 days, years and months, and
  the applications screenshots were taken in, each with its count.
- A capture remembers the application it was taken in (not on Wayland), shown with the
  application's icon (on Windows; elsewhere its initial).

### Editor

- Mouse stamps (K): left, right, double and middle click, scroll and drag.
- Step numbers: Shift+click repeats the last number, a fixed number stamps the same one
  every time, and selected badges can be renumbered.

## 1.0.0

The first release, with unsigned downloads for Windows, macOS and Linux.

### Capture

- Global hotkey (default Ctrl+Shift+X / ⌘⇧X, falls back to Ctrl+Alt+X or Ctrl+Shift+2 if
  taken) and tray menu.
- All monitors are frozen first, then you select a region, also across monitors, with a
  magnifier at the cursor. Click for the window under the mouse, Shift+click for a whole
  monitor. Optional delay of 3, 5 or 10 seconds.
- Every capture lands in the library, is copied to the clipboard and opens in the editor
  (both can be turned off).

### Library

- Thumbnails, search over titles and tags, favorites, tags; stays fast with 100 000 items.
- Copy, export as PNG, JPG or WebP, drag into other apps, delete.

### Editor

- Arrow, line, rectangle, ellipse, text, callout, step numbers, emoji stickers, magnifier,
  highlighter, pixelate.
- Colours, sizes, arrowheads, fills, fonts and text backgrounds; quick styles to save and
  share styles; every tool remembers its last style.
- Layers, blocks, undo/redo, copy and paste between screenshots, filmstrip, zoom, canvas
  that grows when drawing outside the screenshot.
- Annotations stay editable; the original is never changed.

### General

- German and English.
- Settings for language, hotkey, library folder and what happens after a capture.
