# Building a screen in Rekala Studio

Rekala Studio has one desktop component library, [`rekala-ui`](../crates/rekala-ui/src/lib.rs). It draws controls and reports interaction. A screen chooses the controls and turns the responses into editor commands. Project changes go through the [editor](../src/editor.rs) so the desktop and MCP share the same editing rules.

Use the kit for every desktop control. Start with an existing component, extend it for reusable behavior, and keep the part that requires project or editor data in the screen. See the [UI checklist](../.agents/ui-kit.md) and [application Clippy rules](../clippy.toml).

## Run the gallery

Run these commands from the repository root. The first opens a standalone window. The second opens its settings dialog in the light theme.

```powershell
.\studio.ps1 run --locked -p rekala-ui --example gallery
.\studio.ps1 run --locked -p rekala-ui --example gallery '--' --light --settings
```

The [gallery](../crates/rekala-ui/examples/gallery.rs) uses the production controls with local sample values. Click **Play**, edit **Duration**, drag **Opacity** and choose a **Blend mode**. Open **Format** to compare the searchable picker. Click a color to copy its hex value or search the icons and click one to copy its Rust name. Resize the window to see the [narrow layout](images/ui-narrow.png).

![Dark theme with buttons, fields, color roles and searchable icons](images/ui-dark.png)

## Start with an existing screen

| If you are adding… | Read this first | What to reuse |
| --- | --- | --- |
| An Inspector page | [Asset details](../src/desktop/inspector/asset.rs) | The host gathers data and previews. The view takes only the fields it displays and returns an optional action. |
| Another type of asset | [Placement](../src/desktop/library/placement.rs) | Describe the available actions once. The Inspector, library menu and double-click handler each choose how to present them. Dragging waits for the drop target to supply timing and placement. |
| A preference | [Gallery settings](../crates/rekala-ui/examples/gallery/settings.rs) and [app settings](../src/desktop/dialogs/settings.rs) | A typed field ID, a row description and a control that writes into a draft. |
| A resizable panel | [Panel layout](../src/desktop/panels.rs) and [shell](../src/desktop/shell.rs) | The layout owns the dividers and bounds. The panel lays out controls inside those bounds. |
| A command with a shortcut | [Add a command](architecture.md#add-a-command-shortcut-or-menu-item) | Connect a button and a menu item to one action. Give the action a binding in the keyboard catalog. |

Create one `Kit` per egui context. In the app, borrow the existing kit. Only the window host needs to initialize fonts, icon textures and the theme. Keep the component library independent of projects, rendering, file pickers, preferences and MCP. [desktop/kit.rs](../src/desktop/kit.rs) adapts it to project types such as layers.

## Add a button

Use `kit.add_button` in a flowing layout. In a toolbar with measured rectangles, use `kit.button`. Both take the same description and return an egui response. Keep the ID stable when the title, icon or available width changes.

```rust
use egui::Ui;
use rekala_ui::{Button, Icon, Kit};

fn play_button(ui: &mut Ui, kit: &Kit, playing: bool, ready: bool) -> bool {
    let (icon, label) = if playing {
        (Icon::Pause, "Pause")
    } else {
        (Icon::Play, "Play")
    };
    let button = Button::new("transport", label)
        .icon(icon)
        .primary()
        .enabled(ready);
    kit.add_button(ui, button).clicked()
}
```

The caller decides how playback changes. The button needs no access to the player. For an action repeated in several rows, include the stable item ID in its key, such as `("rename", asset_id)`. A row index can point to a different asset after a sort. A label can change while the pointer is down.

* Use `.primary()` for the main action and `.flat()` for a quiet toolbar action.
* Give an icon-only control a name, as in `Button::icon_only("copy", Icon::Copy, "Copy title")`. This supplies a tooltip and an accessible name.
* A disabled button keeps its space. Give it a helpful `.hint(...)` if the user needs to select something first.
* When a row contains several actions, draw all of them before dispatch. Returning early after the first click can hide later controls for one frame.

### Choose the control by what happens on click

**An underline marks the current tab.** Clicking another tab replaces the contents of that panel. A setting that changes the picture, a filter that narrows a list and a button that opens a dialog each have a different role.

| What the click does | Kit API | Example and visible state |
| --- | --- | --- |
| Run a command | `Button::new` | **Play** changes to **Pause**. Both labels describe the next action. |
| Switch panels | `.tab(current)` or `kit.navigation_tab` | **2D canvas** keeps an underline while that view is open. |
| Turn a toolbar tool on or off | `.toggle(on)` | **Loop** keeps its name and gains a rounded, filled outline when on. |
| Change an on/off property | `kit.switch` | **Word wrap** moves the thumb to the right when on. The compact timeline uses the same switch for visibility. |
| Choose one value or tool | `kit.segmented`, `.choice(current)` or `kit.choice_tile` | **Canvas** and **3D plane** change placement. The current value has a neutral outline and a check when the label has room. |
| Check independent options | `kit.checkbox` | **While playing** and **While paused** can both be checked. |
| Inspect a status | `.status(active)` | **MCP ready** uses the accent color. Opening details leaves the connection unchanged. |
| Respond to a notification | `.notification()` | **Update ready** has a dot while an action is available. |
| Open a named command menu outside the menu bar | `kit.menu_trigger` | The project name opens a menu below the title. Elevate the button and tint its chevron while open. |
| Show a top-level menu | `.menu(open)` | **File** has a temporary background while its menu is open. |

Pass the opener ID from the root menu so a submenu keeps its parent highlighted. In the [header](../src/desktop/menus/bar.rs), clicking the project name again closes the menu. Picking **Project settings…** opens the same dialog as **File → Project settings**. Keyboard confirmation belongs to the menu for that frame.

For status without an action, use a label. For a custom illustration such as an aspect ratio or a color swatch, draw the artwork inside `kit.choice_tile`. The kit draws the selected frame and supplies the keyboard target.

The [button roles](../crates/rekala-ui/src/button/appearance.rs) drive both the artwork and the accessibility tree. Keep the label of a [toggle button](https://www.w3.org/WAI/ARIA/apg/patterns/button/) stable as its pressed state changes. A [tab](https://www.w3.org/WAI/ARIA/apg/patterns/tabs/) exposes selection. Menus expose expansion. Focus remains visible independently of each of these states.

```rust
use egui::{Rect, Ui};
use rekala_ui::{Kit, Switch};

fn show_visibility(ui: &Ui, kit: &Kit, cell: Rect, id: u64, visible: bool, locked: bool) -> Option<bool> {
    let control = Switch::new(("visible", id), "Visible", visible).enabled(!locked);
    kit.switch(ui, cell, control).clicked().then_some(!visible)
}
```

The caller can apply the returned value to a settings draft or an undoable edit. A right-click can open a property menu without changing the value.

## Return a typed action

Here is a complete row that can be drawn in a scroller, a panel or a dialog. The owner supplies the selected asset ID. The row returns the requested operation and leaves the asset untouched.

```rust
use egui::{Rect, Ui};
use rekala_ui::{Button, Icon, Kit, metrics};

enum FileRequest {
    Reveal,
    Reload,
}

fn file_buttons(ui: &Ui, kit: &Kit, bounds: Rect, asset: &str) -> Option<FileRequest> {
    let show = Button::new(("reveal", asset), "Show file").icon(Icon::Open);
    let reload = Button::new(("reload", asset), "Reload").icon(Icon::Refresh);
    kit.button_row(ui, bounds, metrics::GAP, [
        (show, FileRequest::Reveal),
        (reload, FileRequest::Reload),
    ])
}
```

For a screen with several rows, build a small view of the selected item, render it and dispatch the result once. Borrow strings and values from the snapshot where practical. Resolve thumbnails before drawing. This keeps file and GPU work out of individual controls.

## Choose controls and layout

| Need | Component | What the screen owns |
| --- | --- | --- |
| A toolbar with actions on the right | [ToolRow](../crates/rekala-ui/src/tool_row.rs) | Call `tail` to reserve the trailing buttons, then `take` for the leading group. Let the middle use the remaining width. |
| A row of tabs | [segments](../crates/rekala-ui/src/segments.rs) with `.tab(current)` or [navigation_tab](../crates/rekala-ui/src/button/navigation.rs) | Use `Navigation::for_width` for the library's inline and stacked presentations. |
| A row of mutually exclusive values | [Kit::segmented](../crates/rekala-ui/src/choices.rs) | Pass stable values and the current selection. Use `.choice(current)` for tools with icons. |
| A list with a fixed header | [ScrollPanel](../crates/rekala-ui/src/panel.rs) and `full_row` | Pass only the body rectangle. Key it by the page or object that should retain its scroll position. Use `.gutter(width)` for a fixed-width body with a reserved scrollbar. |
| Expandable groups | [DisclosureState](../crates/rekala-ui/src/disclosure.rs) | Use a typed group ID. The group title can change independently. Share the list of visible rows between measurement and painting. |
| Single-line text or search | [TextField](../crates/rekala-ui/src/field.rs) and `kit.input` | Keep the buffer in the panel or dialog. Request focus on entry. Handle commit and cancellation at the screen level. |
| A numeric value with a range | [NumberField](../crates/rekala-ui/src/number.rs) and `kit.number` | Supply the range, speed, suffix and precision. Keep the same ID throughout a drag or text edit. |
| A slider or a scrubber | [Slider](../crates/rekala-ui/src/slider.rs) | Map the value to the unit interval and back. The control supports pointer input, arrow steps and cancellation. The host decides how to record the gesture in undo. |
| A bounded visual amount | [Kit::adjustment and AdjustmentLayout](../crates/rekala-ui/src/number.rs) | Follow the [slider rules](#when-to-add-a-slider). Keep the number available for exact entry. |
| A short list of choices | [Kit::select and Kit::select_at](../crates/rekala-ui/src/select.rs) | See [compact dropdowns](#when-to-use-a-compact-dropdown) for placement, details and dismissal. |
| A scrollable list in an existing layout | [scroll_body](../crates/rekala-ui/src/panel.rs) | Give it a stable key. Use `show_rows` for long, uniform rows. |
| Work in progress | [Kit::progress and Kit::task_status](../crates/rekala-ui/src/status.rs) | Turn completed work into a fraction. The status window returns a cancel request to the job owner. |
| A picker | [Dropdown](../crates/rekala-ui/src/dropdown.rs) and [List](../crates/rekala-ui/src/picker.rs) | Keep the selected value and the lifetime of the popup in the screen. A dropdown reports a press. It cannot open a second popup by itself. |

Use egui's normal layout for simple rows of kit components. In a measured panel, allocate the row once. The measured kit controls draw into that rectangle without advancing the layout again. Inside the kit, use `ui.place` when adapting a native widget to an allocated rectangle.

A timeline trim grip, a keyframe and a camera gizmo need their own hit testing. Keep that geometry with the corresponding tool. The desktop sets egui's interaction radius to zero so a click in the gap between two buttons cannot trigger either. Give a small handle its own explicit target and test the cursor on both sides of that target.

### When to add a slider

Start with a number box. People can drag it for small changes or click once to replace the value. Add a slider beside it when **both ends of the range have a useful meaning** and **seeing the position helps someone judge the result**. A technical limit in the data model is a poor reason to draw a slider.

| What the user is setting | Control | Examples |
| --- | --- | --- |
| An exact value, distance, coordinate or time | Drag box | Position, rotation, scale, font size, crop edges, RGB channels, gain in dB, tracking duration |
| How much of something to apply or reveal | Slider and drag box | Opacity, letter reveal, karaoke progress, effect mix, motion blur, a blendshape weight |
| A playback or navigation control | Compact slider with its own scale | Monitor volume, timeline zoom |
| A named setting | Dropdown or segmented choice | Fade curve, quality, blend mode |

![The Layer, text animation and effect Inspectors keep exact numbers, sliders and choices distinct](images/ui-property-controls.png)

- Keep the editable number and keyframe diamond in their usual positions. The slider is a second way to change the **same** value. Typing can be more precise than the track.
- Use `Kit::adjustment` for a form draft and `Kit::adjustment_at` in a measured row. Live properties use [`AdjustmentLayout::for_label`](../crates/rekala-ui/src/number.rs) and [`Kit::slider`](../crates/rekala-ui/src/slider.rs) so the [property adapter](../src/desktop/inspector/rows/amount.rs) can preserve selected keys, locks and undo.
- Reserve the name, value and trailing buttons first. Keep nearby sliders aligned. If the label would be cut off or less than 56 logical pixels remain for the track, show the drag box alone. Timeline rows always use the compact field.
- Display the property's existing units. A half-strength value of `0.5` still accepts `0.5`. Use `display: "percent"` only for a documented mapping between the full property range and 0–100%. A 50% shutter corresponds to 180°. The editor and MCP continue to store degrees.
- A drag offsets selected keys together. A click or typed value sets an absolute value. One drag produces one undo step. Escape restores the starting value. A pointer drag must leave editor shortcuts available. Use Tab to reach a slider and the arrow keys to step it.

### When to use a compact dropdown

Use it to set **one named value** in a short, predictable list. Keep the surrounding controls visible while the list is open. A check marks the stored value. Hover or arrow keys move the highlight. Enter accepts and Escape closes only the list. Clicking the field again or outside it dismisses the list.

| Situation | Pattern |
| --- | --- |
| Two or three short alternatives that fit side by side | `Kit::segmented` |
| One value from up to `metrics::INLINE_CHOICES` fixed options | `Kit::select` in flow layout or `Kit::select_at` in a measured row |
| An existing trigger needs a separate context menu | Attach `Kit::select_popup` to the trigger response |
| Options have a secondary value such as resolution dimensions, precise frame rate or sample count | `Kit::select_details` with `(id, label, detail)` rows |
| Users need to search, inspect thumbnails or choose project content | `Kit::dropdown` with the relevant picker, such as the Scene list or font browser |
| Commands that take different actions | The command menu, with search and submenus when needed |

Use stable IDs for the field and options. Let the kit position the list near its field and flip it at window edges. The [dialog host](../src/desktop/dialogs/body.rs) and [editor shortcuts](../src/desktop/keyboard.rs) defer to an open popup. A selection in Export updates a draft. A selection in the Inspector goes through the editor's normal property command.

### Combine an inline choice with an adjustment

This form edits a local draft. The owner decides whether to apply it or discard it.

```rust
use rekala_ui::{Dropdown, Kit, NumberField};

fn appearance(ui: &mut egui::Ui, kit: &Kit, blend: &mut usize, opacity: &mut u8) {
    let modes = ["Normal", "Multiply", "Screen", "Overlay"];
    let caption = modes.get(*blend).copied().unwrap_or("Choose blend mode");
    let field = Dropdown::new("blend", caption).hint("Blend mode");
    if let Some(mode) = kit.select(ui, field, *blend, modes.into_iter().enumerate()) {
        *blend = mode;
    }
    kit.adjustment(ui, "Opacity", opacity, NumberField::new("opacity", 0..=100).suffix("%"));
}
```

## Add a setting

1. Add a field to the dialog draft and a variant to its field enum.
2. Add `Setting::new(field, title)` to the [SettingsPage](../crates/rekala-ui/src/settings.rs) row list. Add `.note(...)` only when the label leaves something unclear.
3. Draw the field in the page's match on the field enum. Read and write the draft. The page measures the rows it draws, keeps the footer in view and scrolls the body when space runs out.
4. On **Apply**, validate and dispatch a single change. On **Cancel** or closing the dialog, discard the draft. If a child picker is open, Escape should close that picker first.

![Gallery settings in the light theme with a choice, switch, frame count and fixed footer](images/ui-light-settings.png)

## Product name and logo

Use **Rekala Studio** in window titles, Help, the installer and product copy. The editor toolbar uses `Kit::toolbar_logo` for the compact **Rekala** wordmark. Use `Kit::logo` for the full name and `Kit::mark` for the symbol alone. The kit chooses the light or dark lettering. Keep the intrinsic aspect ratio of the [vector artwork](../assets/Rekala-Studio.svg).

## Change the design system

* Define shared sizes in [metrics](../crates/rekala-ui/src/metrics.rs) and color roles in [Palette](../crates/rekala-ui/src/palette.rs). Use `ink` and `secondary` for text. Pair `accent` with `on_accent`. The active state has both a color change and a marker.
* [Add an icon](../crates/rekala-ui/icons/README.md) by name. The build generates the enum and atlas. Click the icon in the gallery to copy the expression.
* Use the kit for every control. If an interaction could work in another screen, build it in the kit with a focused test, even for the first caller. Keep feature drawing with the screen and project rules in the editor. Implement any necessary native widgets inside the kit.

## Verify a change

```powershell
.\studio.ps1 test --locked -p rekala-ui
.\studio.ps1 run --locked -p rekala-ui --example gallery '--' --narrow
.\tools\check_architecture.ps1 -WithBridge
```

The first command checks the components, icon registry and Rust snippets on this page. [Component tests](../crates/rekala-ui/src/tests.rs) send real egui events without opening a window. For a new control, test disabled and keyboard behavior, focus, resizing and changes to nearby rows. Check both themes. Test a long name and a name with combining characters.

Use the [desktop checks](parity.md#reproduce-the-desktop-checks) when a change involves a popup, panel, drag gesture or shortcut. The [architecture check](../tools/check_architecture.ps1) also rejects a dependency from the component library back into the editor or window system.

To save a gallery screenshot, pass `'--' --capture work/gallery.png` to the gallery command. Choose a new path for each capture. You can combine `--light` and `--narrow` with either `--settings` or `--picker`.
