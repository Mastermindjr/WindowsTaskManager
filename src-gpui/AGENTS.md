# Native host and interface

Follow the root permission, isolation, logging and commit rules. See `docs/architecture/frontend.md`, `docs/architecture/host.md`, `docs/design/charts.md`, `docs/design/window.md` and `docs/development/i18n.md`.

## Tables

- Keep built-in NativeTable::draws_rows rows aligned with structural and style changes in tables/body.rs. Run `node scripts/ui-steps.mjs table-rows` and add uncovered states to table-rows.json.
- Adjust CellSpec in tables/cells.rs and CellText, ShapePool and CachedInlineText in tables/cell_text.rs together for font size, padding, alignment or truncation. Compare before and after at multiple scales including 125% and 150%, font sizes and narrow columns. Include visual state in cells::CellValues invalidation. Call release_detached on navigation or popup closure.
- Compare plain.rs and cross-frame CachedInlineText changes pixel by pixel with identical steps. When changing vendored Div, Interactivity, TextLayout or component table rows check plain.rs, tables/cell_text.rs and tables/body.rs and run table-rows.
- Sticky headers and external overlays following scroll offsets request isolated frames during ScrollHandle::gliding(), following scrollbar::Scrollbar. Check same-frame offsets with scrollTrace. Use flip::escaping to draw across cells without modifying or vendoring components.
- Add sortable columns to the enum in tables/sorting.rs and the matching *_order in lists.rs. Preserve preference identifiers and avoid string-key dispatch.

## Invalidation and chart layers

- With hover_fills_in_place on tables and details, fill-only hover skips view redraw. Request explicit redraw for pointer-dependent content such as tips or use richer hover styles like icon_probe. Notify the desktop or refresh the affected title bar or navigation area. Use ViewElement::following for cached views tracking parents. Inspect with ARGUS_GPUI_FRAME_TRACE=1 and passive pointer controls.
- Preserve sample timestamps and unknown and paused states. Avoid copying snapshots or rebuilding tables each frame. Check visible and hidden costs with the window probe after curve, frame scheduling or cache changes.
- Avoid window.paint_path on moving chart pages. Use charts::sparkline_image for small charts, opaque chart_surface backgrounds and charts::Overlay for overlapping content. Keep small images stationary. After order, background or compositing changes enable ARGUS_GPUI_DIAGNOSTICS=1. Verify gpu-chart-handoff and absence of gpu-chart-backdrop-limit (translucent-prefix) and gpu-chart-foreground-reject.
- Wrap text above curves in layered_text or layered for grayscale rendering. RGB subpixel glyphs break page compositing on opaque windows including Windows 10. Run `node scripts/ui-smoke.mjs <tag> --retained --require-chart-layers --opaque-window` and add --hover-retained for new overlays. Check for absence of gpu-chart-foreground-subpixel.

## Text, icons and overlays

- Custom text elements must call window.report_a11y_text during prepaint and use TextLayout::audit or window.audit_text as in tables/cell_text.rs. Use window.with_scroll_mask for scrolling, crop::partly_shown for deliberate clipping, window.with_a11y_text_hidden for measurement, invisible() for hidden placeholders and Text::new_inaccessible for visible duplicate control names. Inspect the complete tree with Windows PowerShell 5.1 UIAutomationClient after first activation and during sampling and animation.
- Register product_icons! in frontend/assets.rs after verifying bundled Lucide filenames under gpui-kit-assets/assets/icons. Use moving_icon and icon_probe with icon_motion.rs for one-shot whole-icon transforms returning to rest.
- Construct fields through widgets::input. Provide locale strings to other components with built-in text. Native field context menus call SetForegroundWindow. Inspect via MN_GETHMENU only on an isolated desktop.
- Use borders and backgrounds for menus, dropdowns, tips and notifications. Disable default shadows explicitly. Retain modal masks and shadows.

## Host and fixtures

- Wrap page-triggered storage and GPU queries in disk_reads markers following commands::disk_details. Keep marker I/O off the UI thread and verify diskReadsHeld. Read disk details only via commands::disk_details, never directly through argus_service::disk_details.
- Match Page and argus_view_logic::views enums instead of strings.
- Register host responses in frontend/answers.rs, frontend/held.rs (keep, forget, has and Heard for unanswered items) and frontend/fixture.rs. Update steps and fixtures/desktop.json with field changes. Never introduce UI fallbacks for test data.
- On tray hide release window atlases in the main window callback. In process_icons.rs and memory_pressure.rs limit background HeapCompact and HeapOptimizeResources to GetProcessHeap(). Never enumerate and compact private heaps.

## Constraints and pitfalls

- Separate platform capabilities from the frontend. Never fake macOS success. Keep pure logic in crates/argus-view-logic without gpui, gpui_kit, windows, argus-app or smol. Run `cargo test -p argus-view-logic` first for pure logic.
- Use actual hardware snapshots and preserve unknown values. Keep slow commands off the UI thread.
- Guard custom mouse handling at the start of native window procedures with shell::ignores_pointer. Check keyboard menu paths with inspectMenu.
- Boxes from plain() and plain_text() cannot have listeners, IDs or opacity. Report tip bounds via on_prepainted without children.
- Import test symbols individually. With use super::* GPUI's test attribute can shadow #[test] and trigger recursion limit errors. Qualify std::time::Duration to avoid glob ambiguity.
- Set hover styles once per element. A second .hover() aborts development builds. Pass colors to helpers already setting hover.
- WindowKind::PopUp has invisible 7 px borders. Size and position by GetClientRect and ClientToScreen to prevent 14 px width loss and bottom clipping.
- Percentage widths such as w_full and size_full on img() derive height from aspect ratio. Set both dimensions explicitly inside fixed-height boxes.
- An absolute().inset_0() probe in overflow_y_scroll can turn end padding into false overflow. Read ScrollHandle::bounds().
- The unpositioned absolute child in gpui_kit::base::ElementExt::on_prepaint can sit one line below its element. Use canvas(...).absolute().inset_0() for test anchors.
- Under UI load background_executor().timer may fire hundreds of milliseconds late. Use SetTimer for sensitive delays such as hover cards.
- Notifying an uncached view leaves its cached descendants intact. Notify them directly or use ViewElement::following.
- Align grouped overlays from the table frame top with FromFrameTop. Different rounding origins can introduce a device-pixel mismatch.
