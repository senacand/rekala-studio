# UI changes in Rekala Studio

Start with [the project rules](../AGENTS.md) and [the component catalog](../docs/design-system.md). Find a comparable screen in the app. Record its layout and interaction before changing it. Use the same theme, viewport size, zoom and selection for the comparison afterward.

## Decide where new UI belongs

**Always use the UI kit.** This applies to shortcuts presented as controls, context menus, new panels, temporary dialogs and low-frequency tools as well as the main editor.

1. Look in [the kit exports](../crates/rekala-ui/src/lib.rs), [gallery](../crates/rekala-ui/examples/gallery.rs) and the nearest working screen. Search by behavior, including the less obvious states such as disabled, mixed, pending and read-only.
2. If a component already does the job, use it. If it lacks one generally useful behavior, extend it with a named option or a small composition of existing controls.
3. If no component fits, describe the control without naming a feature. If it still makes sense in another screen, implement it in `crates/rekala-ui/src` now. Give it a focused API and tests. Use a gallery example or an executable example in the design system so the next contributor can find it.
4. If it needs editorial concepts, compose it in the closest feature module. Keep general controls in the kit. Keep the rule about what the feature does in the editing library. If several panels need the same presentation of a domain concept, share it in the desktop adapter or a small domain view.
5. In the change summary for a new control, identify the component reused or added. If the behavior stays local, explain the dependency that makes it specific.

For example, a slider paired with an editable number is a shared [adjustment](../crates/rekala-ui/src/number.rs). The conversion between tracking duration and frames belongs to [motion tracking](../src/desktop/tracking.rs). A trim handle needs the timeline's hit regions, linked sound, snapping and source limits. Draw it with kit primitives and keep its geometry in [the timeline](../src/desktop/timeline/geometry.rs).

The kit owns standard controls, their input states and their visual language. Use egui directly for layout, event handling and feature drawing where the kit has no corresponding abstraction. Keep the root [Clippy policy](../clippy.toml) active. Resolve a diagnostic by using or improving the component. Avoid aliases, exceptions or hand painting that recreate a stock control. The kit's own [Clippy configuration](../crates/rekala-ui/clippy.toml) lets its implementation call native widget APIs. Check the method paths after an egui upgrade. Clippy can catch direct calls. Review still needs to catch copied behavior and styles.

## Match each control to its purpose

Reserve the underline for the current tab. Use the [control table](../docs/design-system.md#choose-the-control-by-what-happens-on-click) when a new feature needs a selected state. Use `.toggle(on)` for toolbar tools, `Kit::switch` for on/off properties, `Kit::checkbox` for independent options and `.choice(current)` or `Kit::segmented` for one value among alternatives. Draw custom illustrations inside `Kit::choice_tile`.

Keep commands such as Play and Pause as actions. Use `.status(active)` for a button that opens status details and plain text for read-only information. Use `.menu(open)` for a top-level menu and `Kit::menu_trigger` for a named command menu button with a chevron, such as the project name. Keep the control's accessible state in sync with its appearance through the kit. Test new roles in [the interaction harness](../crates/rekala-ui/src/tests/roles.rs).

## Build the screen

- Start with a borrowed view of the values and the smallest typed result the owner can apply. The [asset Inspector](../src/desktop/inspector/asset.rs) is a working example. A kit widget must be usable without a project, filesystem, MCP, windows or renderer. The gallery runs a window outside the library.
- Use the kit's [metrics](../crates/rekala-ui/src/metrics.rs), [palette](../crates/rekala-ui/src/palette.rs), text helpers and [icon registry](../crates/rekala-ui/icons/README.md). Use role names, including for hover, pressed, disabled and focus. Keep content colors such as a user's text fill separate from theme colors. Use the established app logo, MCP symbol and light and dark theme variants.
- Give every interactive item a stable semantic ID. Include the source, object and property where relevant. Labels, list positions and pixels change. Supply an accessible name for an icon, a hint for an unfamiliar action and the full text on hover when a label is shortened.
- Use `ToolRow` to reserve trailing actions before allocating a flexible middle. Allocate a measured row once. Use `ScrollPanel` for a fixed header and `scroll_body` for virtualized or explicitly sized lists. Avoid nested scrollers around the same content. Size menus to the window and reveal overflow. Use a typed disclosure key. Build a single list of rows for measurement and rendering.
- Choose the [number control](../docs/design-system.md#when-to-add-a-slider) by meaning. Start with a drag box. Add a slider only for a bounded amount or progress value someone can judge visually. Keep dimensions, coordinates, color channels, gain in dB and durations precise. Use `Kit::adjustment` or `Kit::adjustment_at` for drafts. Live Inspector properties use `AdjustmentLayout::for_label` and the shared [amount adapter](../src/desktop/inspector/rows/amount.rs). Preserve units, text replacement, multi-key behavior and one undo step. Verify narrow-panel fallback.
- Follow the [dropdown rules](../docs/design-system.md#when-to-use-a-compact-dropdown). Use `Kit::select` or `Kit::select_at` for short single choices, `Kit::select_details` for secondary values and `Kit::select_popup` for existing triggers. Keep project content searchable and commands in action menus. Test the right and bottom edges, repeat-click, keyboard selection and Escape inside a dialog.
- Use `SettingsPage` with a draft for preferences. Apply once, cancel without side effects. Long-running work can report through `Kit::progress` or `Kit::task_status`. The job owner handles cancellation.
- Follow the [extension table](../docs/architecture.md#add-a-panel-or-property) for library tabs, Inspector pages, viewport tools and resizable panels. Preserve position, scroll identity, saved panel widths, maximized views and keyboard access. Keep the viewer large. Extra window space belongs to content.

## Input contracts

| Interaction | Preserve |
| --- | --- |
| Menu, toolbar, search and shortcut | One [Action](../src/desktop/command.rs) and [dispatch path](../src/desktop/actions.rs). Put chords, aliases, conditions and repeat behavior in the [key catalog](../src/desktop/keyboard/catalog.rs). Check F1, command search and hints. |
| Text and popups | Respect selection, IME and OS text commands. An active field, modal or popup owns its keys. Escape returns one level. Reopening a trigger toggles its menu. A right-click at the ruler opens at the pointer. |
| Cascading menus | Reuse [popup routing](../src/desktop/menus/popup.rs). Check diagonal travel into the child, both opening directions, return to a sibling and a click while crossing. Preserve the parent search and scroll. |
| Canvas and timeline | Keep the normal pointer over object bodies. Use resize cursors only at matching edges and handles. Show grabbing during the drag. Hover, press and drag use the same geometry. Selection alone keeps the playhead in place. Respect locks and the underlying object selected by cycling. |
| Multi-selection and edits | A modifier click can become a drag. Delay removing a selected item until release. Preserve axis locking, typed absolute edits, relative drags, one undo per gesture and Escape cancellation. |
| 3D workspace | Keep navigation separate from the shot camera. Single click selects, double-click frames. Preserve projected axis direction even for a foreshortened handle. Use the tool appropriate for the selected object. |

## Check the result

Run the [UI checks](verification.md#desktop-and-controls). Use [event-driven tests](../crates/rekala-ui/src/tests/controls.rs) for controls and [native desktop exercises](../src/desktop/exercise.rs) for integration. Test keyboard, mouse, focus, cancellation and a disabled state. Check long names, non-Latin text, both themes, narrow panels, high DPI and normal size after resizing. Inspect screenshots and the live result. Verify the changed feature as well as the gallery.
