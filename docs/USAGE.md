# Using Xuan

## Install and launch

Xuan runs on Windows 10/11 (x86_64) with DirectX 12 or Vulkan, and on Linux with Wayland or X11 and working Vulkan drivers. Mesa software Vulkan can also run the editor. On Linux, native file dialogs use the desktop portal; install the portal backend for your desktop if dialogs do not appear.

Download the package for your operating system from [Releases](https://github.com/silverling/xuan/releases). GitHub releases provide x86_64 builds.

### Windows

Extract `xuan-<version>-windows-x86_64.zip` into a writable folder and double-click `xuan.exe`. To open a sample composition or specific files from PowerShell:

```powershell
.\xuan.exe --demo
.\xuan.exe photograph.png composition.xuan
```

The portable package needs no installer or administrator access. Keep the accompanying `share` directory for documentation and licenses. To remove the application, delete the extracted folder. Releases are unsigned.

To verify a download in PowerShell, compare the hash to the matching `.sha256` file:

```powershell
Get-FileHash .\xuan-<version>-windows-x86_64.zip -Algorithm SHA256
Get-Content .\xuan-<version>-windows-x86_64.zip.sha256
```

### Linux

For a standalone AppImage, make the downloaded file executable and launch it:

```sh
chmod +x xuan-<version>-x86_64.AppImage
./xuan-<version>-x86_64.AppImage --demo
```

Replace `<version>` with the downloaded version. The AppImage bundles Xuan, its X11/Wayland client libraries, glibc, and a matching dynamic loader; it needs no installation or administrator access. It can run on systems with older glibc, including Ubuntu 20.04. Your system still supplies the Vulkan loader, graphics drivers, and desktop portal. On systems with a newer glibc than the bundled copy, the launcher uses the system's matching libc and loader to support newer graphics drivers. If FUSE is unavailable, run `./xuan-<version>-x86_64.AppImage --appimage-extract-and-run --demo`. To remove it, delete the AppImage. It does not install a launcher or file associations.

Native Linux releases (`.deb`, `.rpm`, and `.tar.gz`) require glibc **2.35** or newer, as provided by Ubuntu 22.04. Use the AppImage on older distributions.

On Debian or Ubuntu, install the downloaded `.deb` with APT so runtime dependencies are installed too:

```sh
sudo apt install ./xuan-*-linux-x86_64.deb
```

On Fedora or another compatible RPM distribution using DNF:

```sh
sudo dnf install ./xuan-*-linux-x86_64.rpm
```

Install one version at a time. These packages add Xuan to the application menu and provide the `xuan` command. Remove them with `sudo apt remove xuan` or `sudo dnf remove xuan`.

For a portable `xuan-<version>-linux-<architecture>.tar.gz` archive, extract it and run:

```sh
scripts/install.sh                 # installs under ~/.local
~/.local/bin/xuan
```

The installer adds a desktop launcher, icons, and the `.xuan` file association. Use `scripts/install.sh /custom/prefix` to choose another location, and add the installation prefix's `bin` directory to `PATH`. You can also run `bin/xuan` directly from the extracted archive.

Each Linux download has a matching `.sha256` file. From the download directory, verify it with `sha256sum --check <package-file>.sha256`.

### Sources and documentation

The separate `xuan-<version>-source.tar.gz` download is for rebuilding the application. The binary packages include a `SOURCES.md` notice under `share/doc/xuan` (`/usr/share/doc/xuan` for Debian/RPM installations) with a link to the matching source release.

Once `xuan` is on `PATH`:

```sh
xuan --demo
xuan photograph.png composition.xuan
```

To compile the application or produce a release archive, see the [development guide](DEVELOPMENT.md). Linux archives built on newer distributions may require a newer glibc; build from source on your target distribution if needed.

### Updates

Xuan does not check for updates unless you ask it to. **Help → Check for Updates…** asks
GitHub now for the latest release of Xuan, and turning on **Check for updates** in
**Edit → Settings… → General** (off by default) asks once a day, at startup or when you
turn it on. Either way the check is one HTTPS request for the latest release of
[jeffory/xuan](https://github.com/jeffory/xuan/releases) on GitHub's API, sent with Xuan's
name and version as the user agent and nothing about you or your files. It runs in the
background, so startup never waits for it, and it gives up after 20 seconds.

When a newer release is out, a dialog shows its version and release notes:

- **Download** opens the release page in your browser. Nothing is downloaded or installed
  until you pick a file there; install it as described above.
- **Skip This Version** stops the daily check from offering that version again. A later
  release is offered as usual, and **Check for Updates…** still shows the skipped one.
- **Later** closes the dialog; the next day's check offers it again.

The daily check stays quiet when Xuan is up to date and when it cannot reach GitHub
(offline, or GitHub limiting requests); **Check for Updates…** says which. Only stable
releases are offered, never pre-releases, and versions are compared by
[semantic versioning](https://semver.org), so a pre-release build is offered its final
release. The settings are kept in an `[updates]` table of the configuration file: `check`,
`last_check` (when the last check started, in seconds since 1970) and `skipped`.

`.deb` and `.rpm` installations can also be updated by installing the newer package with
APT or DNF. The AppImage carries update information, so
[AppImageUpdate](https://github.com/AppImageCommunity/AppImageUpdate) and AppImageLauncher can
update it in place, downloading only the parts that changed.

## Workspace

Xuan has charcoal and light themes (Settings → Appearance → Theme), contextual controls above the canvas, a vertical tool rail, document tabs, and a sidebar of panes on the right. The menu bar shares the titlebar with the window controls. On macOS the menus are in the menu bar at the top of the screen, and the document tabs share the title row with the window buttons. Drag the titlebar to move the window, double-click to maximize, or drag an edge to resize.

The sidebar is a stack of panes, each with a header. Click a header to collapse or expand the pane, drag a header up or down to reorder the stack, and drag the line between two panes to resize them; the Layers pane takes whatever space is left. The **Navigator** pane above it shows the whole image with the visible area outlined, and the **Channels** pane (collapsed at first) the active layer's channels. The **Window** menu shows or hides each pane, and **Window → Reset Panel Layout** restores the default (Navigator, Channels collapsed, then Layers, then any plugin panes). The arrangement is saved with your settings. Plugins can add panes of their own (see [plugins](PLUGINS.md)).

### Document tabs

Each open document and RAW Develop session has a tab, in a bar below the title bar and
above the tool options (on macOS, in the title row itself). The tabs are styled after KDE's: flat, with a document icon, the
title and a **✕**, thin separators between them, and the selected tab a little lighter than
the bar with an accent line along its top edge, open onto the tool options below. The others
get a faint fill under the pointer. The **+** button after the last tab starts a new canvas.
Hover a tab for its full path.

- **Close** a tab with its **✕** (shown on the selected tab and the one under the
  pointer), with the middle mouse button, or with **Ctrl+W**. A tab with unsaved changes
  shows a dot instead of the **✕**, which turns into the **✕** under the pointer; closing
  it asks first.
- **Reorder** document tabs by dragging them; a line shows where the tab will land.
- **Double-click** the empty part of the bar, or click **+**, for a new canvas.
- **New canvas size:** **File → New…** (Ctrl+N) takes a Width, Height and Resolution. The
  **Preset** menu fills them from a list of sizes, each shown with its size, such as
  **Full High Definition (1920 × 1080)** or **A4 (210 × 297 mm)**. While the fields are in
  pixels it offers **Screens** (8K Ultra HD, 4K Ultra HD, Quad HD, Full High Definition, High
  Definition) and **Social** (square, portrait and landscape posts, story / reel, video
  thumbnail, link preview, banner). While they are in a print unit (millimetres, centimetres,
  inches, points or picas) it offers paper sizes instead: **ISO A** (A1–A6), **ISO B** (B4,
  B5), **US** (Letter, Legal, Tabloid / Ledger, Half Letter, Executive) and **Photo** (4 × 6,
  5 × 7, 8 × 10 in), all at 300 ppi. Picking a paper size switches the fields to its unit and
  sets its resolution, so A4 makes 2480 × 3508 px and Letter 2550 × 3300 px; changing the
  resolution afterwards keeps the paper size (A4 at 150 ppi is 1240 × 1754 px). A0 is left out
  because at 300 ppi it is larger than Xuan allows on most computers. The menu shows the preset
  the fields match, in either orientation (a paper size at the current resolution), or
  **Custom** once you type another size. **Swap** exchanges Width and Height (portrait /
  landscape), and **Keep aspect ratio** makes the other side follow the one you type, in the
  proportion it had when you ticked the box or picked a preset. Sizes obey the same limits as
  every canvas. The size and resolution of the last canvas you created are offered next time.
  When the clipboard holds an image, the menu also offers its size under **Clipboard**
  (**Clipboard image (640 × 427)**), in pixels whatever the unit.
- **New canvas background:** **Background** fills the new canvas with **White**, **Black** or a
  **Custom colour** (it starts as the background colour swatch; change it in the well beside the
  menu), or leaves it **Transparent**, the default. The line under the size says which, and the
  choice is remembered for the next canvas, also the one the welcome screen creates.
- **Your own canvas presets:** the bottom of the **Preset** menu has **Save current size as
  preset…**, **Delete preset** (for the preset shown) and **Manage presets…**. Manage presets
  shows the **Pixel sizes** and **Print sizes** lists: select a preset to **Move up** or **Move
  down** within its group, **Delete** it, or give it a new **Name** and **Group** and press
  **Rename**; type a name and group and press **Save current size** to add the size in the
  fields (a print size is kept in the fields' unit, with the resolution). Saving a name already
  in the list replaces that preset, and a new group is added at the end of the menu. **Restore
  Defaults** brings back the built-in lists, and **Open presets file** shows the file in your
  file manager. **Done** (or Esc) returns to File → New as you left it.

  The lists are kept in `canvas-presets.toml` beside the configuration file
  (`~/.config/xuan/` on Linux and macOS, `%APPDATA%\xuan\` on Windows). It is written only
  when you change a list in Xuan (or ask to open it), so until then new releases' built-in
  presets reach you; **Restore Defaults** deletes it. You can edit it by hand, and File → New
  reads it each time it opens:

  ```toml
  version = 1

  [[pixel]]
  group = "Screens"
  name = "Full High Definition"
  width = 1920
  height = 1080

  [[physical]]
  group = "ISO A"
  name = "A4"
  width = 210
  height = 297
  unit = "mm"        # mm, cm, in, pt or pica
  resolution = 300   # optional, pixels per inch; without it the dialog's resolution stays
  ```

  A list the file leaves out is the built-in one, and `pixel = []` empties it. Each list holds
  up to 200 presets, and names and groups up to 64 characters. An entry that cannot be used (no
  name, a zero, negative or fractional pixel size, an unknown unit, a size larger than Xuan
  allows) is skipped, and File → New says so under the menu; hover the note for the details. A
  file that cannot be read at all is reported there and left untouched, and the built-in lists
  are offered until you fix or delete it. Xuan does not keep your comments when it next saves
  the lists, and skipped entries are left out then. Built-in names are translated; names you
  type are shown as typed.
- **Units and print size:** File → New, **Image → Canvas Size…** and **Image → Image Size…**
  show Width and Height in the unit chosen from the **Units** menu beside them: pixels, inches,
  centimetres, millimetres, points (1/72 in) or picas (1/6 in), and in Canvas Size and Image
  Size also percent of the current size. Print units convert through the **Resolution**, shown
  in pixels per inch or per centimetre, so 210 × 297 mm at 300 ppi makes a 2480 × 3508 px (A4)
  canvas. Pixels stay the source of truth: switching units never changes the size, sizes are
  rounded to whole pixels, and the line under the fields shows the pixel size and megapixels
  (and, in Image Size, the memory the pixels take). A size field also takes a value with a unit
  typed after it, such as `10cm`, `4 in`, `210mm`, `12pt` or `50%`; a plain number is in the
  menu's unit. Zero, negative and unreadable sizes and resolutions are refused and the field
  keeps its value. In File → New, changing the resolution of a size in print units keeps its
  print size, so the pixels change. **Image Size**'s **Resample** (on by default) does the same,
  and **Keep aspect ratio** links Width to Height; with Resample off the pixels stay as they
  are, Width and Height (in print units) set the print size by changing the resolution, and
  only the resolution is saved, as one undo step. **Canvas Size**'s **Relative** makes Width
  and Height an amount added to (or, negative, taken from) the current size. The units you
  last chose are saved in the configuration file.
- **Right-click** a tab for **Close Tab**, **Close Other Tabs**, **Close Tabs to the
  Right**, **Reopen Closed Tab**, **Copy Path** and **Show in Folder** (which selects the
  file in the file manager on Windows, macOS and Linux desktops that support it, and
  otherwise opens its folder). Closing several tabs stops at the first one whose
  unsaved-changes prompt you cancel.
- **Keys:** **Ctrl+Tab** / **Ctrl+Page Down** for the next tab, **Ctrl+Shift+Tab** /
  **Ctrl+Page Up** for the previous one, **Alt+1** to **Alt+8** for the first eight tabs and
  **Alt+9** for the last (as in Firefox on Linux; **Ctrl+1** stays Actual Pixels), and
  **Ctrl+Shift+T** to reopen the last closed file. All of them can be changed in Settings →
  Keyboard Shortcuts, where **Close Other Tabs** and **Close Tabs to the Right** can be given
  keys too.
- Tabs shrink as more open, down to a minimum width. Beyond that the bar scrolls: use the
  **‹** / **›** arrows or the mouse wheel over the tabs, or **⌄** for a list of all tabs.

### Command palette

Press **Ctrl+K** (or choose **Help → Command Palette…**) to search every command, tool and plugin action. A filter field has focus as soon as the palette opens; type to narrow the list, and press **Ctrl+K** again, **Esc**, or click outside to close it.

- **Matching** is fuzzy: the letters you type must appear in order, and word starts and consecutive letters rank higher. It looks at the command's name (the matched letters are highlighted), its category, other names such as “hsl” for Hue / Saturation, and its identifier. Several words must all match, so “layer new” works. With the interface in Chinese, the translated names and the English names and aliases both work.
- **Order:** better matches first, then the commands you used most recently. With an empty filter the commands you ran lately come first, followed by everything grouped by category.
- **Each row** shows the name and the shortcut now in effect on the right, so the palette also teaches the shortcuts. Rows under Recent and search results also show their category in grey; under a category's own header it is left out.
- **Keys:** **↑** / **↓** and **Page Up** / **Page Down** move the selection, **Enter** runs it and closes the palette. Hovering highlights a row and clicking runs it.
- **Unavailable commands** (no document open, a job running, or a command of the other workspace) are greyed out and cannot run. In RAW Develop the palette lists the Develop commands and the ones that still apply.
- The palette does not open over a dialog or while a text field has focus. The last 10 commands run from it are saved with your settings (`recent_commands`). Rebind Ctrl+K under **Settings → Keyboard Shortcuts**.

## Editing tools

- **Navigator:** a sidebar pane, above Layers by default, shows a thumbnail of the whole composited document with a blue box marking the part currently visible on the canvas; it follows panning and zooming live. Drag the box to pan, or click anywhere on the thumbnail to centre the view there. Below it, type a zoom percentage into the field and press Enter, use the **−** / **+** buttons, or drag the slider (logarithmic, 1% to 6400%); all zoom about the centre of the canvas. Like every pane it can be collapsed from its header, resized, moved, or hidden from the **Window** menu, and the arrangement is remembered between sessions. The thumbnail is cached and refreshes shortly after you stop editing, switch tabs, or undo/redo. The Navigator is not shown in the RAW Develop workspace, which has its own view controls.
- **Layers:** folders, Photoshop's 27 blend modes (in Photoshop's menu order and grouping: Normal and Dissolve; the darkening modes; the lightening modes; the contrast modes; Difference, Exclusion, Subtract and Divide; then Hue, Saturation, Color and Luminosity), opacity (select a folder to set its own opacity, which dims everything inside it on top of each layer's own; a folder's blend mode stays Normal, so its layers still blend with what is below them, as in upstream Compositor), visibility, locks, drag reordering/nesting, duplication, merge, clipping masks (**Layer → Clipping Mask** clips the active layer to the layer or folder below it; a folder clips to all of its visible layers together, including masks inside it and the folder's own opacity and mask, so the clipped layer follows later edits to the folder's layers; the base's opacity applies to the clipped layers, as in Photoshop; ungrouping the folder releases them), linked or independent raster masks, and copying layers to another project tab.
- **Fill:** under **Opacity** in the Layers panel, Photoshop's Fill for pixel, text and shape layers. Opacity fades the layer and its layer effects; Fill fades only the layer's own pixels, so a text layer with a stroke at Fill 0% shows the stroke alone (a color overlay still covers the shape, and the drop shadow stays hidden under the faded pixels, as with Photoshop's default “Layer Knocks Out Drop Shadow”). A layer whose own pixels clip others keeps clipping them at any fill. In eight blend modes Fill does not fade the layer but weakens the blend, as in Photoshop: Color Burn, Linear Burn, Color Dodge, Linear Dodge (Add), Vivid Light, Linear Light and Difference blend the layer's colour moved toward the mode's neutral colour (white, black or 50% grey), so Linear Dodge at Fill 50% adds half the layer, and Hard Mix softens its hard threshold into a contrast ramp (Fill 0% leaves the backdrop as it is). On a layer with effects in one of these modes Xuan fades the pixels as in the other modes. Each change is one undo step, duplicates and copies keep it, and Photoshop files keep their layers' fill opacity. A fill below 100% saves the project in `.xuan` format 13.
- **Layer effects:** **Layer → Layer Effects…** (also in a layer's right-click menu) adds a stroke (outside or inside), a drop shadow, a color overlay, an inner shadow, an outer glow and an inner glow to a pixel or text layer, with upstream Compositor's defaults. Tick an effect to show it, select it to change its size, angle, distance, blur, color and opacity, or remove it. Changes show on the canvas as you make them; **OK** keeps them as one undo step and **Cancel** puts back what the layer had. Effects are kept with the layer rather than painted into it, so they follow every later edit and can be changed or hidden at any time; the Layers panel marks such layers with “fx”. They follow the layer's mask, and the layer's opacity, folders, blend mode and clipping apply to them as well. Effects are drawn on the GPU when one is available.
- **Transforms:** move, scale, rotate, flip, free perspective distortion, numeric controls, shared transforms for several layers or folders, and snapping to guides, the grid, layers and the canvas (see [Rulers, guides and grid](#rulers-guides-and-grid)). Original source pixels remain available during transforms. Move / Transform has **Ignore Transparent Pixels** checked by default to select only at visible pixels; uncheck it to select and drag anywhere inside a layer's bounds.
- **Selections:** rectangle, ellipse, freehand/polygonal lasso, contiguous/global magic wand, add/subtract/intersect, inverse, feather, outline movement, and moving or duplicating selected pixels.
- **Select menu:** **Layer's Pixels** selects the active layer's opacity (ignoring its mask), **Mask's Black Areas** selects what the active layer's mask hides (grey is partly selected), and **Expand…** / **Contract…** grow or shrink the selection by 1–500 pixels with rounded corners. Contract also shrinks away from the canvas edges, as in Compositor. Soft (feathered) selections keep their soft edge; each is one undo step and runs in the background, so a large amount can be cancelled.
- **Edit → Stroke…** draws a line of colour along the selection's edge on the active pixel layer, as Photoshop's Stroke does: **Width** 1–250 pixels, **Colour** (the foreground colour to start with), **Location** **Inside**, **Centre** (half each side; an odd width puts the extra pixel outside) or **Outside** the edge, **Opacity**, and **Preserve transparency** to paint only over what the layer already shows and keep its alpha. The line reaches as Expand and Contract do, so outside corners round off and a 10 px Outside stroke on a rectangle adds exactly 10 pixels beyond each side; its side on the selection's edge follows that edge exactly, so it meets a fill of the same selection without a seam, and its far side is antialiased, smooth on ellipses and lassos. A feathered selection gives a soft line, and the canvas edges count as an edge (an Inside stroke of Select All borders the canvas). A moved, scaled or rotated layer takes the line where it shows on the canvas and grows to hold it. The line shows on the canvas as the settings change; **Apply** keeps it as one undo step and **Cancel** puts the layer back. The dialog remembers its settings (not the colour) for next time. It needs a selection and an unlocked pixel layer (not text, a shape, RAW, a folder or an adjustment), with the layer's pixels rather than its mask being edited; the command palette finds it as **Stroke…**.
- **Image menu canvas commands:** **Rotate Canvas** turns the whole document 90° clockwise, 90° counter-clockwise or 180°. Layers, masks, guides, paths and the selection turn with it and pixels are not resampled, so text and shapes stay editable (a layer effect's light angle stays as it was, as with Photoshop's global light). **Crop to Selection** crops the canvas to the selection's bounds and is greyed out without a selection. **Trim…** crops away margins that are transparent or the colour of the top-left or bottom-right pixel of the visible image, on the sides you tick. Each is one undo step, and none discards the pixels outside the new canvas. Plugins and the MCP server have `rotate_canvas`, `trim` and (as the `crop_to_selection` command) the same.
- **Select → Paths…** keeps vector paths with the document, as Photoshop's Paths panel does (saved in `.xuan` format 10; they follow Crop, Perspective Crop, Trim, Canvas Size, Image Size, Flip Canvas and Rotate Canvas). A document with no paths offers **Draw with Pen**, which closes the dialog and picks the Pen, and **From selection**. Under **Advanced**, paste SVG path data (`M 0 70 C 12 64 38 64 51 70 Z`: M, L, H, V, C, S, Q, T, A and Z, lowercase for relative) and **Add Path**; select a path to rename or delete it, or to run an action on it, each one undo step: **Fill Path** fills its inside with the foreground colour on the active layer (within the selection, if there is one), **Stroke Path** paints each subpath with the current brush, its size, hardness, opacity and dynamics included (taper the ends with the brush's taper settings), or with the Pencil's hard pixels when **Stroke with** is set to **Pencil**, **Make Selection** selects its inside with antialiased edges, softened by **Feather** and combined by **New**, **Add**, **Subtract** or **Intersect**, and **Shape Layer** makes an editable vector shape layer in the foreground colour that is redrawn from its outline when resized. **Even-odd fill** makes inner subpaths holes. A malformed path says what was expected and at which character. **Make Path from Selection** adds the outline of the selection (where it is at least half selected) as a new path of straight segments, within a pixel of the selection's pixel edges; holes stay holes. Paths come from plugins and the MCP server too (`save_path`), and are drawn with the [Pen tool](#pen-tool). The selected path is shown on the canvas; **Edit with Pen** closes the dialog and picks the Pen to edit it.
- **Select → Color Range…** selects every pixel near colours you click on the canvas, anywhere in the image, as Compositor's does. The panel opens beside the canvas; click the image to pick a colour (the eyedropper's bubble shows it), **Shift**-click to add another and **Alt**-click to take one away, or choose **Pick**, **Add** or **Remove** for plain clicks. **Fuzziness** (0–200) is how far a colour may be from a picked one per channel: within half of it a pixel is fully selected, and the selection fades out linearly up to the full amount, so the edge stays soft. **Invert** selects everything else, such as all but a green screen. The selection and a black-and-white preview update as you go; **OK** keeps it as one undo step and **Cancel** puts back the selection you had. Colours are matched against the image as shown when the panel opened.
- **Select → Subject** (**Ctrl+Alt+A**) selects the main subject of the image as shown, and **Filter → Remove Background** hides the background of the active layer with a layer mask (kept together with any mask it already has; paint the mask to fix it up). Both use the same classical segmentation, with no machine learning: GrabCut, a graph cut that learns colour models of the subject and the background from a border-seeded start and refines them five times, run on a copy at most 512 pixels on its longer side, then scaled back up with a guided filter that follows the image's own edges and gives a soft, anti-aliased edge. It works best when the subject stands out in colour from its surroundings and lies away from the image's edges; a subject that runs off the image (such as a portrait's shoulders) still reaches the edge. Both run in the background with a progress bar and can be cancelled. A plugin can replace the built-in algorithm with a machine-learning model; see [Selection providers](#selection-providers).
- **Magic tool, Object mode:** choose **Object** next to **Wand** in the Magic Wand's options (as Compositor's Magic tool offers Wand and Object). Click an object to select it, or drag a box around it; **Shift** adds to the selection and **Alt** subtracts. It runs the same graph cut as Select Subject on the image as shown: a click marks that spot as certainly the object and keeps only the part connected to it, and a box marks everything outside it as background.
- **Filter → Remove Flat Background (edge colors)** is the earlier matte: it removes the colours connected to the image's edges, within the Magic Wand's **Tolerance**. It works at full resolution, so it keeps hairline detail (logos, line art, product shots on white) that the graph cut's reduced copy can lose, but it needs a flat, even background.
- **Paint:** brush, pencil, eraser, aligned/unaligned clone stamp with layer/all-layer sampling, spot healing, blur/smudge/liquify, dodge/burn/sponge, gradients, paint bucket, rectangles, rounded rectangles, ellipses, vector path shapes (from **Select → Paths…**, plugins or MCP; edit their outlines with the [Pen tool](#pen-tool)), and eyedropper. Live shapes redraw at the new size until their pixels are edited.
- **Dodge / Burn (O):** lightens (**Dodge**) or darkens (**Burn**) the pixels under the brush without an extra layer, mask and adjustment, or with **Sponge** desaturates or saturates them. **Shift+O** moves on to the next of the three. **Range** picks the tones that change most: **Shadows**, **Midtones** (the default) or **Highlights**, judged by each pixel's brightness (Rec. 709 luma) with a smooth falloff into the other tones, so the edges of the effect don't show. **Exposure** (0–100%, 50% by default; also the number keys) is its strength: at 100% a pixel wholly in the range moves halfway to white or black in one stroke. Sponge ignores the range; **Desaturate** (the default) at 100% turns colours grey, and **Saturate** at most doubles their saturation, stopping before a channel clips, so hues and brightness hold. Size, hardness, opacity (the most a stroke can reach), smoothing, brush dynamics, symmetry, the selection and Shift-click straight lines work as with the Brush; the foreground colour isn't used. Going back over a spot within one stroke doesn't add to the effect: the stroke changes each pixel once, from how it was before the stroke, so dabs and overlaps can't build up into blotches. Start a new stroke to go further. Each stroke is one undo step, and a stroke that changes nothing (0% exposure, or only over transparent pixels) adds none. Alpha is never changed, so transparent pixels stay transparent. The tool works on layer pixels only: with the mask as the target it does nothing and says so.
- **Liquify (Shift+R):** the third mode of the Blur / Smudge tool (R), beside **Blur** and **Smudge**: a forward warp that pushes the pixels under the brush along with it, most at the centre and fading to none at the rim, to nudge an edge, a curl of hair or a line without repainting it. **Shift+R** moves on to the next of Blur, Smudge and Liquify. **Size** sets the area that moves; **Hardness** how much of it moves fully before the edge eases off (above 80% it eases as at 80%, so the edge of the warp never tears); **Strength** (the brush's opacity, so pen pressure on opacity drives it) how far the pixels follow the brush: at 100% the pixels under the brush's centre stay with it. Long, fast drags are cut into short steps so the image is never torn or folded over and no holes open; pixels pulled in from beyond the layer's edge repeat its edge pixels. Colour and transparency move together, so a shape on a transparent layer can be pushed out of shape. The warp follows the selection and works on the layer as it is placed, turned or scaled. Each stroke is one undo step, and a stroke that moves nothing (such as over a flat colour) adds none. Text and shape layers become pixels with the first stroke, as with other brushes, and keep their layer effects. Locked layers are refused, and the tool works on layer pixels only: with the mask as the target it does nothing and says so. Liquify runs on the CPU, on all cores.
- **Paint Bucket (Shift+G):** shares **G** with the Gradient, as in Photoshop: **Shift+G** switches between them and **G** picks whichever you used last. A click fills the area around the clicked pixel with the foreground colour, in one undo step. The area is the Magic Wand's: pixels whose colour is within **Tolerance** (0–255 per channel) of the clicked one, only those connected to it with **Contiguous** ticked, or every such pixel on the layer without it. **Anti-alias** also partly fills the pixels just past the area's edge, by how close their colour is, so a fill inside anti-aliased line art reaches the lines without leaving a light ring. **Sample** compares colours on the **Current Layer** or on **All Layers** as shown, which lets you colour line art on a layer of its own from an empty layer above it. **Opacity** (also the number keys) blends the fill. The fill stays inside the selection, refuses locked layers, and paints the mask when the mask is the target (comparing the mask's greys).
- **Eyedropper (I):** a bubble beside the pointer shows the colour under it (top half) over the current brush colour (bottom half), and flips away from the canvas edges. Press and drag to sample continuously; the brush colour updates live and the release keeps it. **Esc** while dragging restores the colour from before the press. The tool options choose the source (current layer or all visible layers) and the sample size (single pixel, 3×3 or 5×5 average). Documents with filter layers are rendered once per edit and reused, so dragging stays smooth.
- **Text:** editable multiline text layers, searchable installed font families, size and color, bold, italic, underline, and strikethrough. Click with the Text tool (T) to place or edit text; double-click a text layer to reopen its live preview. Move and transform text with the Move tool.
- **Per-letter fonts and colours:** select letters in the Text window's text field, then change **Font**, **Colour**, **Bold** or **Italic**: only the selected letters change, and the window says how many are selected. The controls show the first selected letter's style. With nothing selected, or every letter selected, the change applies to the whole layer and replaces the letters' own setting for it (choosing a colour with nothing selected recolours every letter). Letters you type take the style of the letter before them. Size, underline and strikethrough belong to the whole layer; underlines and strikethroughs take the colour of the letters above them. Text on a path keeps each letter's font and colour. Saved in `.xuan` format 17.
- **Text on a path:** in the Text window, **Path** sets the text along one of the document's paths (from **Select → Paths…**), and **None (text box)** puts it back in a box. Each letter moves to its distance along the path and turns to follow it. **Start** (a percentage of the path's length) and the Start / Center / End alignment place the line, **Letter spacing** and **Baseline shift** space it, **Flip to the other side** runs it under the path the other way, **Turn letters with the path** can be unticked for upright letters, and **End size** and **Opacity** ramp the size and opacity from the first letter to the last (17 px shrinking to 7 px, or 95% fading to 55%). Letters past the end of an open path are hidden; on a closed path the text wraps around. The path belongs to the layer from then on: moving, scaling or rotating the layer takes it along, and changing the document path later does not. Text on a path is edited in the Text window, as all text is; the canvas shows it along its path. Saved in `.xuan` format 11. Plugins and the MCP server can set text on a path too (`create_text_layer` and `set_layer` with `path`).
- **Adjustments:** editable Hue/Saturation color ranges, per-channel Levels and Curves, Exposure, Gradient Map, Grain, Black & White (Photoshop's per-color-family weights, defaulting to reds 40%, yellows 60%, greens 40%, cyans 60%, blues 20% and magentas 80%, with an optional tint), Color Balance (cyan–red, magenta–green and yellow–blue shifts for shadows, midtones and highlights, with Preserve Luminosity), Colour Lookup, and Invert. Apply directly or add an adjustment layer, with live preview and selection coverage.
- **Colour Lookup:** **Layer → New Adjustment Layer → Colour Lookup…** (or **Image → Adjustments → Colour Lookup…**) asks for a `.cube` file and maps the image's colours through it, as Photoshop's Color Lookup does; dropping a `.cube` file onto the window adds such a layer too. 1D tables (up to 65,536 entries) and 3D tables (up to 65 points a side, as 33³ and 64³ looks commonly are) are supported, with Adobe's `DOMAIN_MIN`/`DOMAIN_MAX` and Resolve's input ranges. The dialog shows the table's name and size, lets you choose **Tetrahedral** (the default, smoother along greys) or **Trilinear** interpolation for a 3D table, and **Load Table…** swaps in another file. Fade the look with the layer's opacity (at 50% you get half of it) and limit it with a mask; deleting the layer brings the original pixels back. The table is saved inside the `.xuan` project (format 15), so the project no longer needs the `.cube` file. A file that is not a valid table (malformed, truncated, a combined 1D and 3D table, or larger than 32 MiB) is refused with the reason, and the document is left as it was. Tables are applied on the GPU when one is available.
- **Adjustment presets:** **Layer → Adjustment Presets…** keeps a look to use again on other photos. Select the adjustment layers that make it up (other selected layers are left out), give the preset a name and press **Save Preset**; saving under a name already in the list replaces that preset. Pick a preset and press **Apply** (or double-click it) to add the same layers above the active layer of the current document, with their settings, opacity, blend mode, visibility and order, as one undo step. Applied layers are ordinary adjustment layers covering the canvas, so you can edit, mask or delete them without changing the preset; **Delete** removes a preset. Presets are saved as JSON files in the `adjustment-presets` folder beside Xuan's `config.toml`, one per preset, with any Colour Lookup table inside, so they need no other file; a file that cannot be read is skipped. Nothing is synced or sent anywhere.
- **Filters:** Gaussian and Motion Blur with expanded bounds, Add Noise, Lens Correction, and upstream Compositor's Vignette, Bloom / Glow, Dither and Tonal Contrast (each from the Filter menu, inside the selection, or as a filter layer or attached filter); the **Camera Raw Filter** (below); content-aware fill, **Remove Background** and **Remove Flat Background** (see below). Filtering and expensive retouching run in cancellable workers.
- **RAW Develop:** Nikon NEF/NRW, Canon CR2/CR3/CRW, Fujifilm RAF, and Sony ARW open in a dedicated Develop workspace. Adjust white balance, exposure, tone curves, HSL, monochrome and split toning, noise reduction, sharpening, manual lens correction, crop, and brush/gradient masks. Compare before/after and inspect clipping or full-resolution detail. Develop creates an embedded RAW layer; double-click it to edit the original RAW again. Save `.xuan` to retain the source and adjustments, or export a 16-bit sRGB TIFF directly from Develop. See [RAW workflow and limits](RAW.md).
- **Filter → Camera Raw Filter…** (**Ctrl+Shift+A**) opens the same workspace on the active pixel layer, such as a JPEG, PNG or HEIC photo, in a tab of its own. It has Develop's controls and preview: white balance, exposure, contrast, highlights, shadows, whites and blacks, presence, the tone curve, the colour mixer, black & white, split toning, noise reduction, sharpening, local adjustment masks, and **Optics** (chromatic aberration, defringe and vignetting), with before/after comparison and clipping warnings. White balance is a shift relative to the layer as it is: **As shot** changes nothing, and in **Temperature** mode 6500 K is neutral, a lower temperature cools the image and a higher one warms it; **Pick neutral** samples a grey. Everything starts neutral (sharpening and colour noise reduction included, as the layer has already been processed), so Apply without changes leaves the layer exactly as it was. RAW-only controls (the film negative, camera information, distortion, rotation, perspective, crop and 16-bit TIFF export) are not shown, since the filter keeps the layer's size and placement; settings loaded from a file lose them. **Apply** changes only that layer, inside the selection made before the filter opened if there is one, as one undo step; transparent pixels stay transparent. **Cancel** leaves the layer untouched. If the layer is edited in its own tab while the filter is open, Apply refuses rather than overwrite the edit. The filter needs an unlocked layer with pixels, whose pixels (not its mask) are being edited; RAW layers open in Develop instead, and text and shape layers become pixel layers when the filter is applied, as with the other filters. The result is baked into the layer; it is not yet available as a re-editable filter layer.
- **Documents:** independent tab histories, crop, canvas/image size, high-quality downsampling, pixel grid, rulers, guides and a layout grid, pasting copied images or image files as layers, copying and pasting whole layers between documents, Copy Merged, and save-on-close prompts. Undo retains up to 64 steps within a memory budget that grows with the computer's memory (see [Size limits](#size-limits)), keeping at least one step.

Double-click a layer name to rename it inline. Press Enter or click elsewhere to
save, or Escape to cancel. **Rename…** in the layer's context menu opens the same
inline editor. Double-click elsewhere on a text, RAW, filter, or adjustment row
to reopen its settings.

See [keyboard shortcuts](SHORTCUTS.md) for tool and command bindings.

### Selection providers

Select Subject, Remove Background and Object mode use Xuan's built-in classical segmentation by default. Under **Settings → Selection**, each can instead use a plugin that provides it (for example one that runs a segmentation model; see "Providers" in [PLUGINS.md](PLUGINS.md#providers)). The command then runs that plugin, under its usual permissions and prompts, and shows its result as a proposal to **Accept** or **Discard**. If the chosen plugin is disabled, missing, or uses the network while **Disable plugins that use the network** is on, the built-in algorithm runs instead and the status bar says why.

### Rulers, guides and grid

**View → Rulers** (Ctrl+R) shows rulers along the top and left of the canvas,
measured from the image's top-left corner in document pixels, or in the unit chosen
under **Settings → Units & Rulers** or by right-clicking either ruler: inches,
centimetres, millimetres, points, picas or percent of the document's width (top) and
height (left). Print units are converted through the document's resolution, so their
ticks sit over the same pixels at any zoom. Numbered ticks are roughly 70 points apart
at any zoom, in steps of 1, 2, 5, 10, 20, 25, 50, 100 pixels and so on (1-2-5 steps of
the other units), with ten small ticks between them and a longer one at the half: a
centimetre ruler marks each millimetre, 5 mm and the centimetre. Inches, and halves or
quarters of one when zoomed in, are split in eighths.

Drag from the top ruler to create a horizontal guide, or from the left ruler for a
vertical one. With the Move tool, drag a guide to move it (the pointer changes over
it; transform handles take priority), or drag it back onto a ruler to delete it.
Escape cancels the drag. Guides are cyan lines across the whole view, including the
area around the canvas. **View → Show → Guides** (Ctrl+;) hides and shows them,
**View → Lock Guides** (Ctrl+Alt+;) stops them from being created or moved, and
**View → Clear Guides** removes them all. Creating, moving, deleting and clearing
guides are undo steps, and guides follow the canvas through Crop, Trim, Canvas Size,
Image Size, Flip Canvas and Rotate Canvas. Guides are saved in `.xuan` projects.

**View → Show → Grid** (Ctrl+') draws a non-printing layout grid over the
document: a major line every 64 pixels split into eight subdivisions by default.
**View → Grid Settings…** sets the color (Light Gray by default, eight other presets
or a custom color from the swatch), the style of the major lines (lines, dashed
lines or dots), their opacity (45% by default; subdivisions are fainter), the pixels
between gridlines (2–4096) and the subdivisions (1–64, no finer than a pixel). The
grid shows while the dialog is open and changes preview live; **Cancel** puts the
previous grid back and **Restore Defaults** returns to 64 pixels, eight
subdivisions, Light Gray lines at 45%. **OK** saves the grid in the current project
(an undo step) and makes it the default for projects without a grid of their own.
Subdivisions closer than 4 points on screen are left out. The layout grid is
separate from the pixel grid: both can be on, and the layout grid is drawn on top,
on the same physical screen pixels, so where both mark a pixel boundary they share
one line.

**View → Snap** (Ctrl+Shift+;) turns snapping on and off, and **View → Snap To**
chooses the targets: **Guides**, **Grid**, **Layers** (the edges and centres of
other visible layers) and **Document Bounds** (the canvas edges and centre). All but
the grid are on by default; hidden guides or a hidden grid never snap. Snapping
applies when moving layers and selected pixels, dragging resize handles (of an
unrotated layer), drawing marquees, shapes and crops (their start and dragged
corner), moving a selection outline, and dragging guides. A target pulls when it is
within 10 screen points, whatever the zoom; the nearest one wins, and a guide wins
a tie over the canvas, layers and grid. A magenta line marks what the drag snapped
to. Hold Ctrl while dragging to move freely.

The rulers and their unit, grid and guide visibility, Lock Guides, the snap settings
and the default grid are app preferences, saved in the configuration file.

### Crop tool

The Crop tool (**C**) crops the canvas to a box you draw and adjust before applying it, or, in its
Perspective mode (**Shift+C**), straightens four corners you place into an upright canvas.

- **Ratio:** the options bar's **Ratio** menu keeps the box **Free** (any shape; hold Shift for a
  square), at the canvas's **Original** proportions, at **1:1**, **4:3**, **3:4**, **3:2**,
  **2:3**, **16:9**, **9:16**, **9:20**, **5:4** or **4:5**, or at a **Custom** W : H typed beside
  the menu. **Swap** exchanges the ratio's width and height (16:9 becomes 9:16) and turns the box
  with it. A ratio is kept to the pixel: a 9:16 box is always 9k × 16k pixels, so it grows in
  whole steps of the ratio (an odd canvas's own ratio, such as 1001:997, is too fine for that, and
  its sides round to the nearest pixel instead). The ratio stays chosen while Xuan runs, and
  choosing another refits the box inside the one you have.
- **Drawing and adjusting:** drag to draw the box; its size in pixels shows below it and in the
  options bar. Then drag a corner or edge handle to resize it, keeping the ratio (an edge grows
  the other sides about the box's middle), or drag inside it, or use the arrow keys (Shift for 10
  pixels), to move it. The box stays on the canvas, and the canvas outside it is dimmed, with the
  rule of thirds shown while you adjust it. Dragging outside the box draws a new one.
- **From a selection:** picking the Crop tool (pressing **C**) with a selection starts the box at
  the selection's bounds, or at the largest box of the ratio inside them.
- **Apply or cancel:** **Apply** in the options bar, or **Enter**, crops the canvas to the box as
  one undo step, like **Image → Crop to Selection**, and nothing outside the new canvas is
  discarded from the layers. **Cancel**, **Escape** or choosing another tool drops the box.
- **Perspective:** **Shift+C** (or **Perspective** at the start of the options bar) switches the
  Crop tool to Perspective Crop, as Photoshop's Perspective Crop tool does, and back to the box.
  **C** picks the Crop tool in the mode you used last. See below.

#### Perspective Crop

Perspective Crop straightens something photographed at an angle (a document, a screen, a sign)
into an upright rectangle.

- **Corners:** four corners start inset from the canvas edges, or at the selection's bounds if
  there is a selection. Drag each corner onto a corner of the page; drag inside them, or use the
  arrow keys, to move all four. A grid shows how the straightened canvas will be divided, and the
  canvas outside the corners is dimmed. After **Cancel** or **Escape**, click four points to place
  new corners (in any order) or press **Reset** to start again from the canvas or selection.
- **Size:** the straightened canvas is as wide as the average of the top and bottom sides and as
  tall as the average of the left and right ones, rounded to whole pixels. Type a width and
  height in the options bar for another size (an A4 page at 2480 × 3508, say); **Auto** works it
  out from the corners again.
- **Apply:** **Apply** or **Enter** straightens the corners in one undo step. Like the Move tool's
  Distort, it sets a perspective transform on every layer and mask (pixel, text, shape, RAW and
  adjustment layers alike) instead of resampling them, so layers stay registered with each other,
  text and shapes stay editable, and nothing outside the new canvas is discarded. Paths follow
  the perspective; guides, which would no longer run straight across, and the selection are
  cleared. Corners whose sides cross, that make a dent, or that are too close together are refused
  with the reason in the options bar and the status bar, and stay for you to fix. A layer that
  reaches the perspective's vanishing line (the line where the corners' sides would meet, only
  inside the picture for very steep corners) cannot be straightened and is named in an error; a
  folder, or an adjustment layer without a mask, is fitted to the new canvas instead, and a path
  reaching that line is removed (the status bar says how many).

### Pen tool

The Pen (**P**) draws Bézier paths, as Photoshop's Pen does, and edits them.

- **Drawing:** click to add a corner anchor; press and drag to add a smooth anchor whose handles stay symmetric, the out handle under the pointer. A line (or, after a smooth anchor, a curve) follows the pointer from the last anchor. Click the first anchor to close the path. **Enter** or **Escape** finishes an open path, and so does choosing another tool; Delete or Backspace removes the last anchor while drawing. A finished path is added to the document's paths as **Path 1**, **Path 2**… in one undo step, listed in **Select → Paths…**, and shown for editing.
- **Editing:** the Pen also edits the path it shows, so there is no separate Direct Selection tool. Click any document path's outline to show it (or select it in **Select → Paths…**); **Escape** hides it. Drag an anchor to move it with its handles, and drag a handle to bend the curve: on a smooth anchor the other handle turns to stay opposite, keeping its length, and **Alt**-drag moves one handle alone, making the anchor a corner. Click a segment to add an anchor there (the curve keeps its exact shape; drag instead of clicking to move the new anchor at once), and click an anchor to delete it. **Alt**-click an anchor to turn a smooth anchor into a corner, or a corner into a smooth anchor with handles along its neighbours; **Alt**-drag from an anchor pulls out new symmetric handles. Delete or Backspace removes the anchor last added, moved or converted. Each finished drag or click is one undo step.
- **Path shape layers:** when the active layer is a path shape layer, the Pen shows and edits its outline the same way. The outline stays in the layer's own coordinates; the layer grows or shrinks to the outline's new bounds, keeping its rotation and flips, and is redrawn. A warped shape layer's outline cannot be edited.

Paths are drawn over the canvas in screen space, so their lines stay 1 pixel wide at any zoom.

### Pencil

The Pencil paints hard-edged, non-antialiased pixels. Each dab covers exactly the
pixels whose centres fall inside the tip at full coverage times the opacity, so
there is no feathering and no partial-alpha edge. Choose a **Round** or **Square**
tip in the contextual header; size is in whole pixels. Size 1 paints a single pixel.
Odd sizes are centred on the pixel under the pointer and even sizes on the nearest
pixel corner. Strokes are drawn as Bresenham lines between pointer samples, so they
have no gaps, and a pixel is applied at most once per stroke, so overlapping dabs
do not darken at opacity below 100%. Shift-click draws a straight line from the last
point. Pressure scales the size in whole pixels. The Pencil works on layer pixels,
layer masks and mask layers and respects selections, locked layers and undo. Press
Shift+B to switch between the Brush and the Pencil. It pairs well with the pixel grid
shown at high zoom.

### Brush stroke smoothing

Select a painting tool and increase **Smoothing** in its toolbar to reduce small
shakes in mouse or pen strokes. **0%** (the default) turns smoothing off; higher
values produce steadier curves with more distance between the pointer and the
painted tip. The brush outline follows the painted tip, and the smoothing distance
stays consistent on screen when you zoom. Release the mouse or lift the pen to
finish the stroke at its final input position, as a single undo step.

Smoothing applies to the brush, eraser, clone stamp, blur/smudge/liquify, spot healing,
and painting on layer masks. Pressure and tilt continue to control the brush.
Shift-click straight lines bypass smoothing. RAW Develop's mask brushes are
unchanged. **Hardness** controls edge softness independently of stroke smoothing.

### Brush flow

The Brush and Eraser have **Flow** (1–100%, 100% by default) next to
**Opacity**, as in Photoshop. Flow is how much paint one pass lays down;
**Opacity** is the most a stroke can reach. At Flow 20% one pass paints about a
fifth of the opacity, and going back over the same spot without lifting builds
the paint up toward the opacity, never past it. A new stroke starts building
again on top. At 100% the whole opacity goes down at once and overlaps within
a stroke don't darken, as before. Flow works the same when erasing and when
painting a layer mask.

Below 100% the stroke is painted as close dabs (10% of the size apart, or the
**Spacing** from **Brush dynamics**), each laying down a share of the flow, so
one pass lays down the same amount whatever the spacing and however fast the
pointer moves. **Pressure: flow** in **Pen dynamics** scales the flow with
pen pressure. The Pencil and the retouching tools ignore flow. Flow stays set
while Xuan runs, like the size and opacity. Plugins and MCP clients set it per
stroke (`flow`).

### Brush dynamics

The Brush, Pencil and Eraser have a **Brush dynamics** menu in their toolbar.
Everything in it is off by default.

- **Spacing** paints separate dabs this far apart, as a percentage of the size;
  0% paints a continuous stroke. 150% makes a dotted line.
- **Taper in** and **Taper out** grow the stroke from nothing over that many
  pixels at its start, and shrink it at its end, without a tablet. **Taper:
  size** and **Taper: opacity** choose what the taper changes. The end taper is
  drawn when you release the mouse or lift the pen, once the stroke's length
  is known.
- **Scatter** moves each dab randomly off the stroke, up to that percentage of
  the size, and **Count** paints that many dabs at each step.
- **Size jitter**, **Opacity jitter** and **Hue jitter** vary each dab
  randomly: up to that much smaller, more transparent, or turned around the
  colour wheel (100% reaches the opposite hue).

Scatter, a count above 1 or a jitter without spacing paint dabs at 25%. Every
stroke gets a new random pattern. Dabs do not darken where they overlap within
one stroke, as with a continuous stroke. **Reset** turns the dynamics off.
Brush dynamics stay set until you change them while Xuan runs, like the size
and hardness. Plugins and MCP clients set them per stroke (see
[PLUGINS.md](PLUGINS.md)).

### Paint symmetry

The Brush, Pencil and Eraser also have a **Symmetry** menu, which paints every
stroke again as you draw it:

- **Vertical** mirrors the stroke left and right across a vertical axis.
- **Horizontal** mirrors it top and bottom across a horizontal axis.
- **Radial** turns it around the centre into **Segments** copies (2–32), for
  mandalas, starbursts and snowflakes.
- **Off** paints one stroke.

The axis goes through the centre, which is the middle of the canvas until you
type a **Centre X** and **Centre Y** in pixels; **Centre on canvas** puts it
back in the middle. While a Brush, Pencil or Eraser is selected and symmetry is
on, the axis or the radial spokes are drawn as dashed lines over the canvas,
with a circle at the centre.

Each copy is the same stroke mirrored or turned, with the same spacing, taper,
scatter and jitter, so the result stays symmetric. All copies are one stroke:
where they cross they don't darken each other, and one **Undo** removes them
all. Other tools ignore symmetry. Like the brush dynamics, symmetry stays set
while Xuan runs. Plugins and MCP clients set it per stroke.

### Drawing tablets

Wacom, Parblo, and other tablets supported by your system's driver can draw and
operate the interface with the pen. Linux uses native Wayland tablet-v2 or
XInput2 on X11/XWayland. Windows uses Windows Ink; enable **Windows Ink** in the
tablet driver's settings for Xuan. A driver that supplies only mouse events
still works as a mouse, without pressure, tilt, or eraser identification.

Pressure controls brush size by default. Open **Pen dynamics** in the painting
toolbar to control these independently:

- **Pressure: size** scales the selected brush size with pen pressure.
- **Pressure: opacity** scales the selected opacity with pen pressure.
- **Pressure: flow** (Brush and Eraser) scales the selected flow with pen
  pressure, so pressing harder builds up paint faster.
- **Tilt: shape** flattens and rotates the brush footprint with the pen's tilt.
  The cursor outline previews the footprint. This option starts disabled.

These controls apply to raster painting, erasing, clone stamp, blur/smudge/liquify,
healing, and layer masks. Missing pressure data uses the selected size and
opacity; missing tilt data gives a circular brush. Flipping a pen with an eraser
tip temporarily erases without changing the selected tool. Hovering does not
paint, and lifting the tip ends the stroke as one undo step. Fast strokes retain
intermediate pen samples and interpolate their size, opacity, and tilt.

Pen buttons use the platform's secondary and middle pointer actions;
middle-drag pans the canvas. Configure express keys and touch rings as keyboard
shortcuts in your driver or compositor; Xuan uses its normal shortcut bindings.
There is no separate tablet-button mapping editor. RAW Develop's local adjustment
brushes retain their existing fixed-size behavior.

No root access or direct access to `/dev/input` is needed. The tablet must first
work in the desktop session. When reporting a problem, include the tablet model,
driver, desktop/compositor, and whether Xuan is using Wayland, X11, or Windows Ink.

### Attached image effects

An image can contain multiple masks, filters, and adjustment layers. Use its
chevron to expand or collapse the attached layers. Each child affects only that
image; effects run from the bottom child upward. Drag children to reorder them,
use their eye icons to bypass them, and double-click a filter or adjustment to
edit its settings. The original image pixels remain unchanged.

**Layer → New Adjustment Layer** and **Layer → New Filter Layer** create standalone
layers that affect the stack below. Drag an effect onto the middle of an image
row to attach it. Drag it beside an outside row or use **Move Out of Parent** to
detach it. The existing **Filter** menu still applies raster edits directly.

**Add Layer Mask** adds a new mask child to the selected image (or the image of
the selected child); it can be used repeatedly. **New Mask Layer** creates a
standalone mask. Select a mask child to paint it, and use **Link / Unlink** to
control whether it follows its image's transforms. Older single image masks are
shown as children when a project is opened. Save as `.xuan` to preserve the stack.

### Channels

The **Channels** pane, collapsed between Navigator and Layers by default, shows the active layer's **Composite** and its **Red**, **Green**, **Blue** and **Alpha** channels with thumbnails. Xuan is layer-based, so channels belong to the active pixel layer rather than to the whole image; for a text, shape, RAW, folder or effect layer the pane says to select a pixel layer. Which channels you target and view belongs to each open document and is not saved.

- **Click a channel** (or press Ctrl+3, Ctrl+4, Ctrl+5 or Ctrl+6 for red, green, blue or alpha) to target it: painting, Fill, the Paint Bucket, gradients, retouching tools, destructive adjustments and filters from the **Filter** and **Image** menus, and plugin edits then change only that channel, and the canvas shows it alone as grey. **Shift-click** adds a channel to the targets or removes it. **Click Composite** (Ctrl+2) to edit every channel again. The pane's header names the targeted channels, and **View → Channels** lists the same choices.
- A targeted channel takes the matching channel of the colour you paint with, so a mid-grey colour writes 128. In the alpha channel the Brush adds opacity and the Eraser removes it. A stroke that grows the layer starts its new pixels transparent in the channels it does not target.
- **Eyes** choose what the canvas shows without changing the targets. One channel shows as grey; several colour channels show in their colours; alpha shown with colour channels appears as a translucent red overlay where the layer is transparent. One channel always stays visible.
- **Ctrl-click a channel**, or with one channel targeted choose **Select → Load Channel as Selection**, to select each pixel as much as the channel is bright there (value ÷ 255).
- With one channel targeted, **Edit → Paste** writes the pasted image's brightness into that channel of the active layer, centred on the canvas (or where it was copied from), instead of adding a layer.

Edits that change the canvas or the layers themselves, such as Image Size, Crop, Rotate or Merge, always apply to every channel. Adjustment and filter layers, and layer masks, are not limited by the targeted channels.

An image with one plain layer that covers the canvas exactly (full opacity and fill, Normal blending, no mask or effects, not moved) exports as its pixels unchanged, so packed channel maps, such as a game's metallic / occlusion / detail / smoothness texture, keep every channel, including colour where the alpha is zero.

## Files and export

Use **File → Open Compositor Package…** to import an original `.comp` folder package (format versions 1–11, as written by Compositor up to 1.4.5). Save it as `.xuan` to keep editing in Xuan. Folders, opacity, masks, clipping, adjustment layers, guides, live shapes and editable text come across. Parts Xuan cannot show yet are left out, and a summary lists them after opening. Photoshop blend modes, layer effects, and Black & White and Color Balance adjustment layers come across unchanged. Gaussian Blur, Motion Blur and Add Noise adjustments become filter layers. Text keeps its content, font, size and color, and each letter's own color and font; its alignment, spacing and paragraph box are not represented, so the original rendering stays until you edit the text. Line shapes and very large text arrive as plain pixels. See [FORMAT.md](FORMAT.md#importing-compositor-packages) for the details. Image export supports PNG, JPEG, TIFF, WebP and layered OpenRaster (ORA); PNG, JPEG and TIFF carry the document's print resolution. Opening a PNG, JPEG, TIFF or WebP keeps the resolution the file states (PNG `pHYs`, JPEG JFIF density or Exif, TIFF `XResolution`, WebP Exif), so a 300-dpi scan opens as a 300 ppi document; files that state none, HEIC and SVG open at 72 ppi. JPEG has a **Quality** slider with a preview. WebP has a **Lossless** checkbox: on (the default), the file is exact; off, a **Quality** slider (85 by default) writes a much smaller lossy file, with the same preview. WebP keeps transparency either way. PNG, JPEG, TIFF and WebP also have a **Scale** (1–400 %, shown with the pixel size it makes) and an approximate **Estimated size**. Both the preview and the estimate are made in the background a moment after you stop changing the settings, so the dialog never waits on them: the estimate encodes the image with the export's own encoder, whole up to about a megapixel and from tiles taken across it at full size beyond that. A scaled export keeps the print size, so its resolution scales with it (300 ppi at 50 % is written as 150 ppi). OpenRaster keeps the layers at the document's size. The Export dialog remembers these choices until Xuan quits.

Photoshop files (`.psd` and `.psb`, 8-bit RGB) open with **File → Open**, import into the open document with **Import as Layer** (inside a folder named after the file), or can be dragged onto the window. CMYK, Lab, Grayscale, Indexed and 16- or 32-bit files are refused; convert them to RGB Color, 8 Bits/Channel in Photoshop first. Folders, layer masks, opacity, fill opacity, visibility, clipping and all of Photoshop's blend modes stay editable, as do Levels, Curves, Exposure, Invert, Black & White and Color Balance adjustment layers, strokes, shadows, glows and color overlays, solid-filled rectangle and ellipse shapes, and simple horizontal text, including letters in their own font or colour (which keeps Photoshop's rendering until you edit it). Other vector shapes, smart objects, fill layers and vertical or warped text come in as pixels; bevels, satin, gradient and pattern overlays and other adjustment layers are left out. When anything changes, a list of the conversions appears first and nothing is applied until you choose **Import** (Enter); **Cancel** (Esc) leaves your documents as they were. Files whose layers don't fit the [size limits](#size-limits) have their layers cropped to the canvas. A file with artboards opens one tab per artboard, named after it and the artboard's size, showing what the artboard shows: its layers cropped to it, placed from its top-left corner, over its white, black or custom background colour (added as a layer named Artboard Background). If the only tab open is a new document you haven't touched, the first artboard takes its place. Layers outside every artboard are left out, and artboards too large to open are skipped; the list before importing names both. **Import as Layer** brings each artboard in as a folder named after it, laid out as on the Photoshop canvas, inside the folder named after the file. See [FORMAT.md](FORMAT.md#importing-photoshop-files) for the full mapping and limits.

SVG drawings (`.svg`, and gzip-compressed `.svgz`) open with **File → Open** as a new document at their own size: their `width` and `height`, else their `viewBox`, else 1,024 pixels on the long side, keeping the drawing's shape. **Import as Layer**, dragging onto an open document, or pasting a copied SVG file draws the file as large as fits the canvas, centred, so it stays sharp instead of being scaled up from a small picture. Transparency is kept. The drawing becomes pixels; it is not editable as paths. Xuan never loads anything an SVG links to: `<image>` links to other files or web addresses are left out, as are web fonts and external stylesheets. Text and embedded bitmap pictures are not drawn either; convert text to outlines before saving the SVG. When a file had any of these, a notice lists them after opening. SVG files over 64 MiB (also once a `.svgz` is decompressed), damaged files, files that take more than 30 seconds to draw, and sizes over the [size limits](#size-limits) are refused with a message.
OpenRaster files (`.ora`, from Krita, GIMP or MyPaint) open the same way: **File → Open**, **Import as Layer** (inside a folder named after the file) or a drop onto the window. Stacks become folders, and layer names, positions (negative ones too), opacity, visibility, locks, the selected layer and blend modes come across, including the Photoshop-style modes Krita writes with its own names. Xuan's folders always pass through, so a stack's own blend mode, and the isolation of a stack whose layers blend, are listed before importing; so are Krita's filter layers and anything else left out. To go the other way, choose **ORA** in **File → Export Image…**: folders and pixel layers stay editable, with their blend modes, opacity and positions, and the file holds a merged image and a thumbnail for other programs. Text, shapes, layer effects, masks, Fill and transformed layers are drawn into their layer's pixels, and adjustment, filter and mask layers are merged with the layers below them; the dialog lists what will be flattened, and a notice repeats it after exporting. See [FORMAT.md](FORMAT.md#openraster-import-and-export) for the mapping and limits.

HEIC/HEIF photos (`.heic`, `.heif`, and `.hif`, including uppercase extensions) open directly on Linux and Windows using the bundled decoder. Use File → Open, import as a layer, or drag a photo into the editor. The primary still image is imported, including tiled images and container rotation/mirroring; sequences and unsupported HEVC coding features report an error. Images use the editor's 8-bit raster pipeline and follow the [size limits](#size-limits). Saved `.xuan` projects embed the decoded pixels, so the original HEIC file is no longer required. HEIC export is not supported. Nikon NEF/NRW, Canon CR2/CR3/CRW, Fujifilm RAF, and Sony ARW import use the bundled Rawler library. No external converter is required for these formats. See the [project format](FORMAT.md) for details about saved documents.

### Collages

**File → New Collage…** lays several photos out in a grid of cells with borders. Choose a
**Layout**: a **Grid** of 1–10 columns by 1–10 rows, **One large, two small** (a large cell
beside two stacked ones) or **One large above three**. Set the canvas **Width** and **Height**,
the **Spacing** between cells, the **Border** around them, the **Corner radius** of the cells and
the **Border colour**; a small picture shows the result, and a layout whose border and spacing
leave no room for the photos cannot be created. **Choose photos…** picks the photos, which fill
the cells in order (extra photos are left out; a photo that cannot be read is reported and its
cell stays empty). Empty cells show grey.

The collage is made of ordinary layers, so everything stays editable: a **Border** rectangle
filling the canvas with the border colour, and one folder per cell (**Cell 1**, **Cell 2**, …)
holding the cell's **Frame**, a rectangle shape, with the photo clipped to it. Select a photo
and move or scale it (Move tool, Free Transform) to choose what shows in its cell.

To fill cells afterwards, select a cell (its folder, frame or photo) and use **File → Import
Image as Layer…** or drop images onto the window and choose **Insert as layer**: the first image
fills the selected cell, scaled to cover it, replacing the photo it had, and further images fill
the empty cells after it. RAW, Photoshop, OpenRaster and SVG files are added as ordinary layers.

**Image → Collage Layout…** changes the layout, spacing, borders, corner radius and border colour
later, in one undo step. Photos move and scale with their cells; cells the new layout does not
have are removed with their photos, and new cells start empty. The canvas keeps its size (use
**Image → Canvas Size…** first to change it). The layout is saved in the project
([format version 16](FORMAT.md#collages-version-16)).

### Drag and drop

Drag image, Photoshop, OpenRaster or RAW files onto the window to add them. With no document open they
open as new documents. With a document open, one prompt covers the whole drop:
**Insert as layer** (default, Enter), **Open as new document**, or **Cancel**
(Esc). `.xuan` projects and project folders always open as new documents without
a prompt; in a mixed drop they open after you answer, even if you cancel. Drops
that arrive while a dialog, background job, error, save prompt, or Develop is
open are queued and handled once it closes.

Several images inserted together are one undo step (**Insert Layers**). On
Wayland, Xuan knows where the drop landed: images dropped on the canvas are
centred on that point, or on the nearest edge of the canvas when dropped in the
margin around it. Elsewhere, and on X11, Windows and macOS, they are centred on
the canvas. Also on Wayland, an image dragged out of a web browser (PNG, WebP,
JPEG or GIF) is added as an image named "Dropped image". A drag that holds only
a web address, with no image, is not downloaded; the status bar says so.

### Files changed by other programs

When another program changes an open `.xuan` project on disk (a script, a sync tool, a Git
checkout, an agent), Xuan picks up the new content by itself, usually within a second. Xuan
waits until the file has been quiet for a moment and compares its content with what it last
opened or saved, so touching the file, or Xuan's own **Save**, changes nothing. The file is
read and loaded in the background.

- A project with no unsaved changes is reloaded in its tab. The zoom, the scroll position,
  the selected layers that are still in the file and the selection outline stay as they
  were; the undo history starts again.
- A project with unsaved changes keeps them, and a bar above the canvas says **This file was
  changed by another program**. **Reload** replaces your changes with the file's content;
  **Keep mine** keeps your version, which the next **Save** writes over the file.
- While you are in the middle of an edit (a drag, an open dialog, a running job), the reload
  waits until you finish.
- A file that is still being written, or that does not load, is left alone: the open
  document stays as it is, and the next change is tried again.

Only `.xuan` projects are followed. PNG, JPEG, Photoshop and other files open as new
projects without a file of their own, so a later change to the original file is not
picked up; reopen it to see the change.

## Plugins

Plugins add menu actions, sidebar panes and file formats. Install one with
**Plugins → Install from Folder or Zip…** (or drop its folder or `.zip` on
**Plugins → Manage Plugins…**): Xuan checks it, shows what it is and what it
asks for, and copies it only when you press **Install**; installing it again
updates it. You can also place its folder in the plugins directory shown under
**Plugins → Manage Plugins…** (`~/.config/xuan/plugins/` on Linux,
`%APPDATA%\xuan\plugins\` on Windows) and press **Reload**. Every plugin asks
before it first runs. Plugins that need a Python environment or models come
with a setup script for you to run once; Xuan never runs it (see
[Setup convention](PLUGINS.md#setup-convention)). Plugins that declare permissions, such as
network access or an API key, ask for them before they first run. Their
settings are edited in the same window.

A plugin is a program that runs with your rights. Xuan controls what it sends
the plugin and what it does for it, but it cannot stop the plugin itself from
reading your files, or from contacting a server unless it blocks the
plugin's network (below), so install plugins you trust. When
a plugin that says it uses the network is about to receive your image,
regions or text, Xuan names the hosts it declared, lists what will be sent and
waits for **Send** or **Cancel**; **Don't ask again for this plugin** skips
the question until the plugin's folder, command or permissions change, or you
press **Ask Again** in **Plugins → Manage Plugins…**. To keep such plugins
from running at all, turn on **Disable plugins that use the network** in
**Settings → General** or at the bottom of **Plugins → Manage Plugins…**:
their panes show why they are empty and their actions are greyed out.

On Linux, **Block network for plugins that don't declare it**, next to it,
keeps every plugin that declares no network hosts from opening network
connections, `localhost` included; the permission dialog and **Manage
Plugins…** then show **Network blocked by Xuan (Linux)** for it. It is off by
default for now. A plugin that talks to a server on your own machine, such as
ComfyUI or Ollama, has to declare it as a host to keep working. If Xuan cannot
block a plugin's network, it does not start the plugin. See
[Blocking the network](PLUGINS.md#blocking-the-network).

A plugin action opens a dialog built from the inputs it declared. Actions that
work on marked parts of the image switch to the **Region** tool: drag boxes
over the canvas, or add the current selection as a region, and fill in each
box's details. The result arrives as a proposal above the canvas with
**Compare**, **Accept** and **Discard**; accepting is one undo step. Generated
layers remember what produced them, so **Layer → Re-run Plugin Action…** can
repeat the action with changes.

Some plugins edit for someone else, such as the **MCP Server**, which lets an
AI agent like Claude Code work on your image (see the
[agents guide](AGENTS-GUIDE.md)). Before such a plugin's first edit in a
session, Xuan asks **Allow … to edit your documents for this session?**:
**Allow** or **Deny** hold until the plugin stops or starts a new session,
and **Always Allow** turns on auto mode, which **Edit without asking (auto
mode)** in **Plugins → Manage Plugins…** turns off again. Each edit is still
one undo step. A plugin can never save or open files by itself: saving or
exporting for it opens the usual save dialog, titled with the plugin's name,
where you choose the place, and opening a file it names asks first, showing
the file's path.

Plugin actions run in the background while you keep working, and you can
start another one, even on the same document. Running jobs are shown at the
right of the status bar with their progress and **Cancel**; with several, a
count such as **1 of 2** lists them all. Their results arrive one at a time as
proposals to **Accept** or **Discard**. Messages from plugins and from Xuan
appear in the same place for a few seconds.

Plugins that generate images can also offer them where you work, not only in
their menus: the sparkles button next to New Layer (**New layer with AI**), the
**AI Region** tool in the toolbox (draw a box, say what to do there: edit,
add or replace), and a **Generate** tab in **File → New…**, where **Exact
size** makes the canvas exactly the size typed, with the image as a layer you
can move to reframe it. Each shows just a prompt and **Generate**; the model,
quality and other options are under **Advanced**.

The repository ships examples under `plugins/`: a histogram pane (Python), a
region inverter (Rust) and a Comfy Cloud client that generates and edits images
and layers with Comfy's own workflow templates. See [plugins](PLUGINS.md) for
the manifest, the protocol and the SDKs.

## Current limits

The photo editor uses an 8-bit sRGB raster pipeline. RAW Develop uses floating-point camera data and offers direct 16-bit TIFF output with an sRGB profile; its photo-layer render uses the existing 8-bit pipeline. Imported raster ICC profiles are not converted or preserved. `.comp` versions 1–11 and 8-bit RGB Photoshop PSD/PSB files can be imported; Xuan writes neither format. OpenRaster files are read and written, with the flattening described above. Selections and undo history are session state and are not saved in project archives.

Select Subject and Remove Background use a classical graph cut (below) instead of Apple's Vision foreground model, so results differ from Compositor on cluttered photos; a plugin can supply a machine-learning model instead. Content-aware fill uses a portable texture-matching implementation, so its results differ from Compositor. Spot healing follows Compositor's algorithm and offers the same Content-Aware, Create Texture and Proximity Match modes. Initial zoomed-out canvas previews are capped at 4096 pixels per side. At 100% zoom and above, the preview uses full document resolution up to the device's texture limit; the pixel grid (see below) appears when individual document pixels can be displayed. Filter Apply uses full layer dimensions and export uses full document dimensions. Imports, saves, and raster adjustments can temporarily occupy the UI thread. Vulkan is the verified rendering path; OpenGL surface availability depends on the driver.

### Size limits

Layers are kept in memory, 4 bytes per pixel, so how large a document can be follows the
computer's memory. No limit is ever below 100 megapixels, what Xuan allowed before.

| Limit | Rule | 16 GiB | 32 GiB | 64 GiB | 128 GiB |
| --- | --- | --- | --- | --- | --- |
| One canvas, layer or mask | a pixel per 64 bytes of memory | 268 MP | 536 MP | 1,073 MP | 2,147 MP |
| Layers that opening or importing a file adds (masks have the same again) | a quarter of the memory | 1,073 MP | 2,147 MP | 4,294 MP | 8,589 MP |
| Undo history | an eighth of the memory | 2 GiB | 4 GiB | 8 GiB | 16 GiB |
| RAW files embedded in one project | a thirty-second of the memory | 512 MiB | 1 GiB | 2 GiB | 4 GiB |

- Sides are at most 65,535 pixels, JPEG's own limit. WebP export stores at most 16,383
  pixels a side and TIFF export at most 4 GiB; export PNG for anything larger. Photoshop
  `.psd` files are at most 30,000 pixels a side (Photoshop's rule; `.psb` files can be
  larger), and so are Compositor packages.
- Only opening and importing files, and plugin results, count the total. Editing in Xuan is
  never refused for it, and **Save** never refuses a document for its size. A project made on
  a computer with more memory may be too large to open on one with less; the message says
  what this computer allows.
- An image file is read whole, so it may be up to 8 bytes per pixel of the image limit (a
  16-bit RGBA TIFF) and at least 512 MiB; a Photoshop file up to a quarter of the memory and
  at least 1 GiB.
- The memory is the physical memory, or the control group's limit when that is lower, as in
  a container. To try the limits of another computer, start Xuan with `XUAN_MEMORY` set to
  its memory, for example `XUAN_MEMORY=16G xuan` (bytes, or a K, M, G or T suffix).

## Language and settings

Open **Edit → Settings…** (Ctrl+,). The sidebar's **General** category contains the
language selector: **English** or **简体中文**. Changes apply immediately and are
saved automatically. Chinese glyphs are bundled with the application.

**General** also has **Check for updates** (off by default), which asks GitHub once a day
whether a newer release is out; see [Updates](#updates).

The **Appearance** category's **Theme** chooses the interface colours:

- **System** (the default) follows your desktop's light or dark preference, and
  stays dark when the desktop states none. On Linux, Xuan asks the desktop portal
  (KDE Plasma, GNOME and Flatpak), then KDE's colour scheme, GNOME's
  `color-scheme` setting and the GTK theme name; on Windows, the "Choose your app
  mode" setting. A change on the desktop reaches Xuan within a few seconds.
- **Light mode** and **Dark mode** always use those colours.

Xuan also takes your desktop's accent colour for highlights, selected menu rows,
default buttons and sliders (the portal's or KDE's accent, GNOME 47's accent colour,
or Windows' accent colour), made a little lighter or darker where needed so text on it
stays readable. Without one it uses its own blue. Turn off **Use system accent
colour** (on by default) to always use Xuan's blue. Both settings are saved.

The change applies immediately. Only the interface changes colour: your document,
exports and the colours of selection outlines, guides and handles drawn over it are
the same in both themes.

It also sets the **Window title bar**:

- **Compact** (the default): the menus share the title bar with minimize,
  maximize, and close buttons on the right. Under GNOME the buttons follow the
  desktop's `button-layout` setting for side and order, and under KDE Plasma the
  `ButtonsOnLeft` / `ButtonsOnRight` of `kwinrc`. On macOS the menus are in the menu bar
  at the top of the screen, and the document tabs sit beside the system's own window buttons
  instead.
- **System**: the desktop draws the title bar, window buttons, and resize borders,
  and the menus sit in a normal bar below it.

On Linux, **Window buttons** (shown for Compact) chooses the artwork:

- **Match desktop theme** (the default) draws the buttons with the images of your
  desktop theme, including their hover, pressed, and unfocused states and the restore
  button, so they match native windows. Xuan looks for them at run time, in this
  order: the decoration images that KDE Plasma's GTK integration (kde-gtk-config)
  writes to `~/.config/gtk-3.0` and `gtk-4.0` (KDE only); the images of the current
  GTK theme (`gtk-theme-name` in `settings.ini`, or GNOME's setting) under
  `~/.local/share/themes`, `~/.themes` and `$XDG_DATA_DIRS`; then the
  `window-close-symbolic`, `window-minimize-symbolic`, `window-maximize-symbolic` and
  `window-restore-symbolic` icons of the current icon theme, coloured like the title
  bar text. The file names are read from the theme's CSS, not assumed. A state a theme
  has no image for is shown with the normal image and a light highlight. A theme's
  own hover and pressed images, including the close button's, are drawn as they are.
  When the close button comes from the icon theme, hovering or pressing it draws a
  circle in your colour scheme's negative (red) colour, read from `kdeglobals`
  (`ForegroundNegative`), as Breeze does. Changing the
  decoration, colour scheme, or icon theme updates the buttons within a few seconds,
  without restarting Xuan. A line under the option says which of these sources is in
  use and which file draws the hovered close button.
- **Built-in** always draws the monochrome buttons that come with Xuan. They are
  also used when the theme provides no usable images, and on Windows.

The title bar changes immediately. Compact windows have rounded corners, which need
a window created with transparency: after switching from **System**, corners stay
square until Xuan restarts. On macOS a title bar change applies after Xuan restarts.
Earlier releases also offered a drawn macOS-style title bar; a configuration file
that still names it (`title_bar = "macos"`) opens with Compact.

The **Pixel grid** settings control the overlay: zoomed in past a threshold (500% by default), Xuan outlines individual image
pixels with a thin, semi-transparent grey grid that stays visible on light and
dark content. It fades in over the first quarter of the threshold above it, so it
does not pop on. Lines follow the document's pixel boundaries at any pan, zoom, and
display scale, and are snapped to physical screen pixels. The grid is only a screen
overlay: it is never part of exports, copies, or saved files. It also appears in the
RAW Develop canvas, where one image pixel is one RAW output pixel, for pixel peeping.

Turn it on or off with **View → Pixel Grid** (on by default). Set the zoom level in
**Settings → Appearance → Show pixel grid above** (200% to 6400%, default 500%).
Both settings are saved. **View → Pixel Grid** has no default shortcut, but you can
assign one under **Keyboard Shortcuts**. A canvas whose preview is
limited by the graphics card's texture size cannot show one texel per pixel, so
the grid is hidden there.

The **Keyboard Shortcuts** category lists every command, tool and plugin action by
menu, with the keys that run it. Search by name or key, click a shortcut and press
new keys (Escape cancels, Backspace removes it), add a second shortcut with **+**, and
restore defaults per command with **Reset** or all at once with **Reset All**. Keys
that another command already uses prompt to **Reassign** or **Cancel**. Single letters
are kept for tools, and Enter, Escape, Space, Tab, the arrows and the number keys
belong to the editor. Menus, tool tips and **Help → Keyboard Shortcuts** (F1, which
also has a **Customize…** button) show the keys in effect. See
[keyboard shortcuts](SHORTCUTS.md) for the defaults.

Quit with **File → Quit** (Ctrl+Q). It asks about unsaved changes and open Develop
sessions, like closing the window.

Preferences are separate from projects and window layout:

- Linux: `$XDG_CONFIG_HOME/xuan/config.toml`, or `~/.config/xuan/config.toml` when
  `XDG_CONFIG_HOME` is unset or not an absolute path.
- Windows: `%APPDATA%\xuan\config.toml`.

The file is created when a preference changes. Adjustment presets (**Layer → Adjustment Presets…**) are
kept beside it, in the `adjustment-presets` folder. For example:

```toml
language = "zh-CN" # Use "en" for English (the default).
title_bar = "system" # Or "compact" (the default).
window_buttons = "theme" # Compact buttons: "theme" (the default on Linux) or "builtin".
rulers = true # View → Rulers (off by default).
show_grid = false # View → Show → Grid.
show_guides = true # View → Show → Guides.
lock_guides = false # View → Lock Guides.
recent_commands = ["merge", "tool_hand"] # Run from the command palette, newest first (up to 10).

[snap] # View → Snap and Snap To.
enabled = true
guides = true
grid = false
layers = true
bounds = true

[grid] # The default layout grid (View → Grid Settings…).
spacing = 64
subdivisions = 8
color = "light_gray" # Or light_blue, light_red, green, medium_blue, yellow, magenta, cyan, black, custom.
custom_color = [179, 179, 179]
style = "lines" # Or "dashed_lines" or "dots".
opacity = 45

[keybindings] # Only the shortcuts you changed (Settings → Keyboard Shortcuts).
merge = "Ctrl+Shift+M"
invert_selection = "" # No shortcut.
```

Missing options keep their defaults, so files from older releases still load.

Invalid or unreadable configuration is reported and the app starts with defaults.
Saving uses an atomic replacement and preserves other TOML options. An invalid
existing TOML file must be corrected before settings can be saved. Operating-system
file dialogs and technical diagnostics may follow the system language or English.
