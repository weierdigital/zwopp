# Feature specification

What Zwopp should do, written from a user's perspective.

Legend: ✅ done · 🚧 in progress · ⬜ planned · Phase in brackets.

## Capture

| Feature | Description | Status |
|---|---|---|
| Global hotkey | Starts a region capture from anywhere | ✅ (0) |
| Tray menu | Capture, open library, quit | ✅ (0) |
| Region selection | Drag a rectangle on a frozen image of the screen; size shown in pixels | ✅ (0) |
| Whole monitor | Single click during selection | ✅ (0) |
| Cancel | Esc or right-click | ✅ (0) |
| Multi-monitor | One overlay per monitor | ✅ (0) |
| Magnifier | Zoomed view of the pixels under the cursor while selecting, with position and colour | ✅ (2) |
| Window capture | Hover highlights a window, click captures it (cut from the frozen frame); Shift+click or a click on the bare desktop takes the whole monitor | ✅ (2) |
| Cross-monitor selection | A drag may continue onto other monitors; the parts are joined, gaps between monitors of different sizes stay transparent | ✅ (2) |
| Delay | Capture after 3/5/10 s, from the tray menu or the picker next to "New screenshot"; the window hides at once | ✅ (2) |
| Capture modes | A bar at the bottom of the overlay (or ←/→, Tab) switches between screenshot, panorama and GIF; the mode stays for the next capture; video shows as "coming soon" (ADR 0009). "Library" and "Editor" (newest screenshot) leave the capture for the app | ✅ (4) |
| Panorama | Select the area that scrolls, then scroll down in it: Zwopp joins the frames into one tall image (fixed headers and footers once, up to 30 000 px); every frame counts, so smooth and fast scrolling work; window corners, spinners, sidebars and the scroll bar stay out; a bar next to the area shows the height and warns when scrolled too far at once; Done or the hotkey ends it | ✅ (4) |
| GIF recording | Select an area and click through what you want to show (up to 60 s, 15 fps); mouse pointer and clicks (Windows) are drawn in; saved as a looping GIF that only stores what changed. Copy (Windows), drag and export hand over the GIF file | ✅ (4) |
| Auto-scroll | Panorama scrolls by itself (Windows): down to the end, or for content wider and longer than the area row by row like a lawn mower, sideways only too; the steps adapt so frames always overlap; stops a little after the last content where the rest is empty (spreadsheets in any app); moving the mouse takes over (going down: on by hand without a seam) | ✅ (Windows) |
| Auto-scroll on macOS and Linux (X11), upward panorama, recordings across monitors | | ⬜ |
| Edit GIFs | Trim, shorten pauses, annotations on all frames | ⬜ |
| Video | MP4/WebM | ⬜ |

## Library

| Feature | Description | Status |
|---|---|---|
| Auto-save | Every capture is stored; originals are never overwritten | ✅ (0) |
| Clipboard | Capture is copied to the clipboard | ✅ (0) |
| Grid + preview | Thumbnails, newest first | ✅ (0) |
| Delete | | ✅ (0) |
| Search, tags, favorites | Full-text search in title and tags; every word must match, in any order, also as part of a word | ✅ (1) |
| Navigation sidebar | Search on top, then all / favorites / last 7 days, years with their months, and the applications screenshots were taken in, each with its count; combines with the search | ✅ (3) |
| Source application | A capture remembers the application of the window under the centre of the selection (not on Wayland). Its icon is saved once into `icons/` of the library (Windows; elsewhere its initial on a colour of its own) and shown in the sidebar and preview | ✅ (3) |
| Thumbnails | Small lossy WebP previews, generated in the background, served via `thumb://` | ✅ (1.5) |
| Large libraries | Virtualized grid and filmstrip, pages loaded on demand; tested with 100 000 items | ✅ (1.5) |
| Drag out | Drag a card from the library, or the "Ziehen" handle in the editor, into another app; it receives a PNG named after the title (a copy, never the library's file) | ✅ (2) |
| Export everything | Settings, `zwopp export-library`: a folder with every image under a readable name, title/tags/date/favorite as XMP in each PNG, `screenshots.json`, `screenshots.csv` and a README (ADR 0013) | ✅ (4) |
| Import | A folder of images or another tool's library | ⬜ |
| OCR | Search text inside screenshots | ⬜ (v2) |

## Editor

All annotations are stored as vector objects next to the original (non-destructive),
see [document-format.md](document-format.md). Changes are saved automatically.

| Tool | Description | Status |
|---|---|---|
| Select / move / resize | Drag, transform handles, arrow end points; new shapes stay selected | ✅ (1) |
| Arrow | Color, size | ✅ (1) |
| Rectangle | Outline, color, size | ✅ (1) |
| Text box | Click (grows with text) or drag (fixed width, wraps); color, size | ✅ (1) |
| Highlighter | Rectangle marker, multiply blend | ✅ (1) |
| Blur / pixelate | Pixelates the original underneath | ✅ (1) |
| Draw outside the image | Canvas grows automatically, new area is transparent | ✅ (1) |
| Delete area | Mark an area with the select tool, press Del: image becomes transparent there, shapes inside are removed; edge strips shrink the image | ✅ (1) |
| Crop and extend | Handles on the edges and corners of the output frame: dragging inwards cuts off for good, outwards adds transparent space; the image is not scaled | ✅ |
| Undo / redo | Ctrl+Z / Ctrl+Y | ✅ (1) |
| Layers panel | Every element is listed and selectable (also pixelate areas); the bottom layer "Original" holds the screenshot and always stays; further layers are only created by the user and can be renamed, hidden, locked, deleted and reordered; elements move between layers by drag and drop | ✅ (1) |
| Paste as block | Pasted content (several elements, e.g. a whole screenshot with annotations) becomes one block in the active layer, not a new layer | ✅ (1) |
| Blocks | Ctrl+G groups the selection into a block (e.g. a pasted screenshot with its annotations) that is picked, moved and scaled as one; double-click opens it to edit single elements; Ctrl+Shift+G dissolves | ✅ (1) |
| Block frame | Optional border around a block, color and width from the palette | ✅ (1) |
| Move to layer | "Verschieben nach" in the layers panel, select all elements of a layer | ✅ (1) |
| Stacking order | Bring forward/backward, to front/back (Ctrl+↑/↓, Ctrl+Shift+↑/↓) | ✅ (1) |
| Multi-select | Shift+click, marking an area, Ctrl+A; move and scale as a block | ✅ (1) |
| Copy / paste between screenshots | Ctrl+C copies the selection, or with nothing selected the whole edit (screenshot + annotations); Ctrl+V pastes it as a selected block, every element stays editable | ✅ (1) |
| Filmstrip | Library along the bottom of the editor, Alt+←/→ to switch | ✅ (1) |
| Zoom & pan | Ctrl+wheel / Ctrl+± zoom at the cursor, Ctrl+0 / "Einpassen" fills the window, Ctrl+1 actual pixels; wheel, middle mouse or Space+drag to pan; sharp at every zoom level (HiDPI-aware, high-quality downscaling) | ✅ (1) |
| Line, ellipse, filled shapes, arrowhead styles | Line tool (L) and ellipse (E); rectangles and ellipses outlined or filled; lines and arrows with no, filled or open heads at either end | ✅ (2) |
| Text background, fonts | Sans serif, serif or monospace; optional coloured box behind the text, the text contrasting in black or white | ✅ (2) |
| Callout / speech bubble | Text in a coloured bubble with a pointer: drag from the point it refers to to where the bubble goes (C); the pointer stays on target when the bubble moves and has its own handle | ✅ (2) |
| Step numbers | Each click places the next number in a round badge (N); Shift+click repeats the last number; a fixed number stamps the same one every time; selected badges can be renumbered | ✅ (2, 3) |
| Guided toolbar | Tools in eight families on a rail at the left (the one used last in front), options beyond colour and size under "More", rare actions in a right-click menu and "Share", one-time tips and "new tool" dots; "show every tool" in the settings (ADR 0007) | ✅ (3) |
| Pen | Freehand line (P) in the tool colour and size, moved and scaled like other shapes | ✅ (3) |
| Fill bucket | Click fills the connected area of similar colour (F) with the tool colour; tolerance in four steps | ✅ (3) |
| Magic wand | Click picks an area of similar colour (W), Shift+click adds; delete it (transparent) or keep only it, which also trims the image — e.g. to cut out an icon | ✅ (3) |
| Mouse stamps | Left, right, double and middle click, scroll and drag as mouse symbols for instructions (K), in the tool colour | ✅ (3) |
| Emoji / stickers | 40 emojis to pick from (S); click places one, sized by S/M/L/XL, scaled freely | ✅ (2) |
| Magnify | Drag over an area (M): a framed inset twice as large appears next to it, round or square, joined to the marked source; inset and source move on their own. Shows blurred areas pixelated, never the hidden pixels | ✅ (2) |
| Quick styles | Save the current style with "+", apply with a click or 1–9; rename, delete, export and import them in the settings. Every tool also starts with its style from last time | ✅ (2) |

## General

| Feature | Description | Status |
|---|---|---|
| Language | German and English, picked from the system language or set in the settings; tooltips name keys as on the keyboard (Strg / Ctrl / ⌘) | ✅ (2) |
| Report a problem | Tray menu and settings: shows version, system and the last log lines (user name left out), then opens GitHub's bug or idea form filled in with them; copy the details instead; log file with rotation (ADR 0011) | ✅ (4) |
| Updates on request | A new version is offered above the library and in the tray menu; one click downloads, verifies (signed) and installs it; "check for updates" in the settings (ADR 0010) | ✅ (4) |
| First start | Language, capture hotkey and start at login in three steps, on every system; skippable; not shown to someone who already has screenshots (ADR 0014) | ✅ (4) |
| Background | Start at login (into the tray, no window); one instance, a second start brings it forward; a closed window is unloaded after two minutes, so waiting costs no CPU and little memory (ADR 0008) | ✅ (3) |
| Settings | Language, appearance (light, dark or like the system; also ☀️/🌙 in the library), capture hotkey (press to record; keys needed for typing, app shortcuts and system keys are refused; on Windows take over Print from the Snipping Tool), library folder (after a restart), copy / open in the editor after a capture, reset tool styles, quick styles; also from the tray menu | ✅ (2) |

## Export & automation

| Feature | Status |
|---|---|
| Copy annotated image to the clipboard | ✅ (1) |
| Export to file (PNG / JPG / WebP): save dialog in the library preview and the editor (Ctrl+Shift+S), format by file extension, named after the title; JPG puts transparency on white, WebP is lossless | ✅ (2) |
| CLI: `zwopp capture` (monitor, window by title or app, focused window, rectangle), `list`, `show`, `export`, `windows`, `monitors`, `open`; `--json` for scripts; same executable as the app (ADR 0012) | ✅ (4) |
| ~~MCP server (`zwopp mcp`)~~: removed again in 1.4.1, agents use the command line (ADR 0012) | ❌ |
| Claude Code skill (`skills/zwopp`): installed from the settings with this installation's path; recommended for agents with a terminal | ✅ (4) |
| Terminal setup: the command for each system that makes `zwopp` available (PATH, `/usr/local/bin`, `~/.local/bin`) | ✅ (4) |
| Annotate from the command line (renderer outside the webview) | ⬜ |
| Local HTTP API (loopback, token, OpenAPI) | ⬜ (v2) |
