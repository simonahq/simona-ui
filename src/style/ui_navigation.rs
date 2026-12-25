use crate::style::metrics::UiMetrics;
use crate::style::ui_button::{ButtonSpec, ContentAlign, draw_button};
use crate::wrapper::navigation::{NavEvent, NavItemStyle, NavOrientation, Navigation};
use imgui::Ui;

/// Renders navigation items using `ui_button::draw_button` with selection animation.
pub fn draw(ui: &Ui, nav: &mut Navigation) -> NavEvent {
    let m = UiMetrics::default();
    let _id = ui.push_id_int(nav.element.id.0 as i32);

    if nav.element.x > 0.0 || nav.element.y > 0.0 {
        ui.set_cursor_pos([nav.element.x, nav.element.y]);
    }

    let item_h = m.nav_item_height * m.scale;
    let content_pad = item_h * m.content_padding_factor;
    let icon_s = (item_h * 0.44).clamp(12.0 * m.scale, 18.0 * m.scale);

    let mut event = NavEvent::default();

    for (idx, item) in nav.items.iter_mut().enumerate() {
        let _item_id = ui.push_id_int(idx as i32);
        if nav.orientation == NavOrientation::Horizontal && idx > 0 {
            ui.same_line();
        }

        let show_icon = item.icon.is_some() && nav.item_style != NavItemStyle::TextOnly;
        let show_text = nav.item_style != NavItemStyle::IconOnly || item.icon.is_none();

        let text_w = if show_text {
            ui.calc_text_size(&item.label)[0]
        } else {
            0.0
        };
        let icon_space = if show_icon {
            icon_s + if show_text { m.padding() * 1.1 } else { 0.0 }
        } else {
            0.0
        };
        let item_w = match nav.orientation {
            NavOrientation::Vertical => {
                if nav.element.width > 0.0 {
                    nav.element.width
                } else {
                    ui.content_region_avail()[0].max(icon_space + text_w + content_pad * 3.5)
                }
            }
            NavOrientation::Horizontal => icon_space + text_w + content_pad * 3.2,
        };

        let active = idx == nav.active_index;
        let mut spec = ButtonSpec::new("##nav_btn", [item_w, item_h]);
        spec.label = show_text.then_some(item.label.as_str());
        spec.icon = if show_icon { item.icon } else { None };
        spec.align = match nav.orientation {
            NavOrientation::Vertical => ContentAlign::Start,
            NavOrientation::Horizontal => ContentAlign::Center,
        };
        spec.selected = active;
        spec.accent = item.color;
        spec.fill_idle = false;
        spec.rounding_selected = true;

        let resp = draw_button(ui, spec, &mut item.hover_anim, Some(&mut item.selection_anim));
        if resp.clicked {
            nav.active_index = idx;
            event.switched = Some(idx);
        }
        if resp.right_clicked {
            event.right_clicked = Some(idx);
        }
    }

    event
}
