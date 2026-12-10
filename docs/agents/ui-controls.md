# Launcher control consistency

Use the `ui-control-consistency` skill when it is available. This guide contains the launcher-specific contract and remains applicable when the personal skill is unavailable.

## Shared controls

- `src/ui/buttons.rs` owns the compact button style, fonts and glyph centering. Read its constants and helpers before changing a control.
- `src/ui/field.rs` owns the outlined pill and everything you type in: `field::search`, `field::text` and `field::number`. Do not build a `TextEdit` or `DragValue` elsewhere. Every field has the same height, font and vertical centering; a caller picks only the width. `field::number` is typed and applies on Enter or when the field loses focus.
- `src/ui/empty.rs` owns the message shown when there is nothing to list: a short title and a hint, centered both ways. Use `empty::page` where a page's list would start and `empty::list` inside a card or dialog. Do not put a loose label at the top left, and keep explanations of a control in its tooltip.
- `src/ui/names.rs` owns the manager for lists the user names, such as library folders and project categories: name field, create or rename, card rows and the note below. Change both dialogs there.
- `src/ui/menu.rs` owns everything that pops up: `menu::button` for "..." menus, `menu::context` for right-click menus and `menu::submenu`. A page supplies rows only; frame, spacing, fonts and hover colors come from `menu::style`. A test fails when a page builds its own popup, dropdown or field.
- `src/ui.rs` owns `Canvas::control_text`, `Canvas::styled_button`, icon geometry and canvas scaling.
- `src/ui/scrollbar.rs` owns `AppComboBox` and themed scrolling. Use it for launcher dropdowns, with `buttons::selectable_value` for options so the open list retains the same glyph alignment as the selected label. Its list opens through `menu::button` and grows with its rows up to a maximum height.
- `src/ui/loading.rs` owns circular loaders. Use `loading::spinner(theme)` for white on dark surfaces and dark on light surfaces. Use `loading::sidebar_spinner(theme, highlighted)` on sidebar buttons so the loader matches the black text on the gold highlight. Both use the same size, stroke and animation. Run `scripts/check-ui-controls.ps1` to check for standalone spinners.
- `src/theme.rs` and `themes/` own the other theme colors.

## Button states

Every button has a default, a hover (lighter) and a pressed (darker) fill. All three are versions of the same color, and the text and icon color never changes.

- Use `primary_button`, `danger_button`, `neutral_button`, `cancel_button`, `secondary_button`, `tab` or `selectable` from `src/ui/buttons.rs`. They already follow the rule.
- `buttons::icon_action` is the square icon button on card rows: solid gray, or solid red for removing.
- For a custom-painted button, use `buttons::state(&response)` with `.fill(base)`, or `.fill_with(base, hover)` when the theme defines a hover color. Use `.ghost(surface)` for a button with no fill until hovered.
- To give egui buttons another base color, call `set_button_fill` from `src/theme.rs`. Do not set only one of the widget states.
- Near-white fills in the light theme cannot get lighter, so `hover_fill` tints them slightly instead.
- Keyboard focus is an accent outline, not a fill. The sidebar's gold fill marks the current page, not hover.
- Text links have no fill, so they may change their text color on hover.

## Surfaces

Pages and dialogs share one look: solid fills without outlines.

- Shape tells actions from filters. Actions are solid rectangles. Tabs, filters, dropdowns and text fields are outlined pills, solid accent when selected: use `buttons::tab`, `buttons::tab_value`, `AppComboBox` and the `field` functions.
- Buttons that are not a primary, update or danger action are solid `theme.control()` with semibold labels and no border. Icons on them use `theme.text`. Menu rows have no resting fill and keep the regular weight.
- `Canvas::outline_button` is the one outlined button: the Plugins button on an engine card, next to the solid Launch button. Its outline is `theme.control()`, and hovering fills it with that same gray. It turns gold when plugins have updates.
- A blue bottom edge on an engine card marks the default engine, unless the user turns it off in Settings. Corner badges are for the kind of build, such as "Preview 2".
- A focused text field has an accent outline.
- Cards use `paint_card`, `Canvas::card` or `card_frame` from `src/ui.rs`. They fill with `theme.tile()`, use `CARD_RADIUS` and have no border, on pages and in dialogs.
- Projects, Library and Storage each have one bar at the top, filled like a card, with every control centered on one line and the tabs below it. `src/ui/page_bar.rs` owns its size, its two sides and the second row in narrow windows. Center a title next to controls with `Canvas::centered_text`.
- An on/off setting on the Settings page or in Download settings uses `downloads::toggle`. Checkboxes are for picking items and for options of a single action.
- A card with actions gets slightly brighter while hovered (`card_hover_fill`), never an outline; use `hover_card` when the content sizes the card. An available update is a gold tint and edge.
- Dialogs have no border. Say the action once, in the title; the subtitle names the item, and the confirm button is just the verb, such as "Remove".
- Popups have no border. The selected row is solid accent and a hovered row the gray of a button, in every menu and dropdown.

## Geometry contract

Controls in a toolbar share the compact control height from source, one row center and consistent padding. Canvas positions are design coordinates; flow widgets use logical UI points. Apply canvas scale once when crossing between them. OS display scaling then maps logical points to physical pixels.

Button labels, selected dropdown text and adjacent icons must align to a stable font-specific baseline. The shared helper normalizes text to the capital-height box of Segoe UI / Semibold. Descenders extend below that baseline; they must not pull a whole word upward. A word's complete glyph mesh center is not its typographic center. Preserve control heights and hit areas while normalizing text, and keep its origin on the font pixel grid so renderer rounding cannot shift different buttons differently. The shared text layout uses an even physical-pixel height; painted button bounds are snapped before placing their contents. Verify this at both toolbar row positions, since nominally centered text can round differently. Align an icon and label as a group; derive positions from the control center and measured text width.

Preserve typing, clearing, focus, tooltips, menus, disabled states and text contrast. Follow the button states above and reuse the established warning colors. When fixing a shared control, inspect its callers in page toolbars and dialogs before declaring it done.

## Verification

Run the relevant UI geometry tests (`cargo test --locked --bin engine-workspace`), then build and render the affected pages with the existing layout probe. Discover current probe arguments in `src/ui/layout_probe.rs`; outputs belong under ignored `target/` folders. Add `--pointer=x,y` in logical points to render a hovered control. For controls shared by these pages, cover Workspace, Projects, Library and Vault Cache in dark and light themes, including the smallest supported window. The probe's widths are logical points; record the actual native display scale separately.

Inspect full rows and tight crops at native resolution. Compare the initial capital's visible pixel center, control edges, dropdown arrows and the icon's visible bounds; include labels with and without descenders. Check a search field both empty and filled, plus hover/disabled controls and an open dropdown or action menu. Nominal galley boxes and complete-word mesh bounds can both pass while the text still looks raised. Add a regression test at the actual icon-button call site and verify it catches the previous behavior.
