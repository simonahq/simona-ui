//! Modular draggable HUD widgets built on [`crate::backend::draggable::Draggable`].

pub mod container;
pub mod timer;
pub mod watermark;

pub use container::{HudContainer, HudRow, HudRowStyle};
pub use timer::TimerWidget;
pub use watermark::{Watermark, WatermarkIcon};

use crate::backend::draggable::{DragResult, Draggable};
use crate::style::colors::active_theme;
use crate::style::metrics::UiMetrics;
use crate::style::shadow::ShadowStyle;
use crate::style::ui_hud;
use crate::wrapper::layout::Rect;
use imgui::{Condition, StyleVar, Ui, WindowFlags};

/// Standard ImGui window flags for a floating HUD widget.
/// Passes input through (`NO_INPUTS`) whenever `can_drag` is `false`.
pub(crate) fn hud_window_flags(can_drag: bool) -> WindowFlags {
    let mut flags = WindowFlags::NO_TITLE_BAR
        | WindowFlags::NO_RESIZE
        | WindowFlags::NO_MOVE
        | WindowFlags::NO_COLLAPSE
        | WindowFlags::NO_SCROLLBAR
        | WindowFlags::NO_SAVED_SETTINGS
        | WindowFlags::NO_BACKGROUND
        | WindowFlags::NO_FOCUS_ON_APPEARING;
    if !can_drag {
        flags |= WindowFlags::NO_INPUTS;
    }
    flags
}

/// Formats a stack-allocated ImGui window ID `"##hud_<id>"` without heap allocations.
pub(crate) fn hud_win_id<'a>(buf: &'a mut [u8; 32], prefix: &str, id: u64) -> &'a str {
    use std::io::Write;
    let mut cur = std::io::Cursor::new(&mut buf[..]);
    let _ = write!(cur, "{prefix}{id}");
    let len = cur.position() as usize;
    std::str::from_utf8(&buf[..len]).unwrap_or("##hud")
}

/// Shared floating HUD window shell used by all `wrapper::hud` widgets.
/// Updates [`Draggable`] inside the ImGui window scope so Z-order (`is_window_hovered`) is respected.
pub(crate) fn draw_hud_window(
    ui: &Ui,
    prefix: &str,
    draggable: &mut Draggable,
    size: [f32; 2],
    rounding_override: Option<f32>,
    shadow: ShadowStyle,
    content: impl FnOnce(&Ui, Rect),
) -> DragResult {
    let m = UiMetrics::default();
    let theme = active_theme();
    draggable.set_size(size);

    let initial_rect = draggable.rect();
    let rounding = rounding_override.unwrap_or(theme.radius) * m.scale;

    let _pad = ui.push_style_var(StyleVar::WindowPadding([0.0, 0.0]));
    let _border = ui.push_style_var(StyleVar::WindowBorderSize(0.0));

    let mut id_buf = [0u8; 32];
    let win_id = hud_win_id(&mut id_buf, prefix, draggable.element.id.0);

    let mut drag_res = DragResult {
        dragging: draggable.dragging,
        moved: false,
        pos: draggable.pos(),
        preview_pos: draggable.preview_rect().map(|r| r.min()),
    };

    ui.window(win_id)
        .position(initial_rect.min(), Condition::Always)
        .size(initial_rect.size(), Condition::Always)
        .flags(hud_window_flags(draggable.can_drag))
        .build(|| {
            drag_res = draggable.update(ui);
            let hovered = ui.is_window_hovered() && draggable.is_hovered(ui.io().mouse_pos);
            // Always draw panel at `initial_rect` (this frame's ImGui window rect) so outline
            // and contents never separate by 1 frame, and render Ghost preview on foreground list.
            ui_hud::draw_hud_panel(ui, initial_rect, rounding, shadow, drag_res.dragging, hovered);
            content(ui, initial_rect);
            if let Some(preview) = draggable.preview_rect() {
                ui_hud::draw_drag_ghost(ui, preview, rounding);
            }
        });

    drag_res
}
