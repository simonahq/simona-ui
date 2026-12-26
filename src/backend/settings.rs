use crate::backend::animation::AnimValue;
use crate::backend::bind::BindState;
use crate::wrapper::element::Element;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoolStyle {
    Checkbox,
    Toggle,
}

pub struct BoolSetting {
    pub element: Element,
    pub label: String,
    pub value: bool,
    pub style: BoolStyle,
    pub bind: Option<BindState>,
    pub anim: AnimValue,
}

impl BoolSetting {
    pub fn new(element: Element, label: impl Into<String>, value: bool) -> Self {
        Self {
            element,
            label: label.into(),
            value,
            style: BoolStyle::Checkbox,
            bind: None,
            anim: AnimValue::smooth(if value { 1.0 } else { 0.0 }),
        }
    }

    pub fn with_style(mut self, style: BoolStyle) -> Self {
        self.style = style;
        self
    }

    pub fn with_bind(mut self, bind: BindState) -> Self {
        self.bind = Some(bind);
        self
    }
}

pub struct ModeSetting {
    pub element: Element,
    pub label: String,
    pub options: Vec<String>,
    pub selected: usize,
    pub open: bool,
    pub open_anim: AnimValue,
}

impl ModeSetting {
    pub fn new(element: Element, label: impl Into<String>, options: Vec<String>) -> Self {
        Self {
            element,
            label: label.into(),
            options,
            selected: 0,
            open: false,
            open_anim: AnimValue::smooth(0.0),
        }
    }
}

/// Multi-select boolean setting (multiple independent flags).
pub struct MultiBoolSetting {
    pub element: Element,
    pub label: String,
    pub items: Vec<(String, bool)>,
    pub open: bool,
    pub open_anim: AnimValue,
}

impl MultiBoolSetting {
    pub fn new(element: Element, label: impl Into<String>, items: Vec<(String, bool)>) -> Self {
        Self {
            element,
            label: label.into(),
            items,
            open: false,
            open_anim: AnimValue::smooth(0.0),
        }
    }
}

pub struct SliderSetting {
    pub element: Element,
    pub label: String,
    pub value: f32,
    pub min: f32,
    pub max: f32,
    pub bind: Option<BindState>,
    pub anim_value: AnimValue,
}

impl SliderSetting {
    pub fn new(element: Element, label: impl Into<String>, value: f32, min: f32, max: f32) -> Self {
        Self {
            element,
            label: label.into(),
            value,
            min,
            max,
            bind: None,
            anim_value: AnimValue::fast(value),
        }
    }

    pub fn with_bind(mut self, bind: BindState) -> Self {
        self.bind = Some(bind);
        self
    }
}

pub struct BindSetting {
    pub element: Element,
    pub label: String,
    pub state: BindState,
}

impl BindSetting {
    pub fn new(element: Element, label: impl Into<String>, state: BindState) -> Self {
        Self {
            element,
            label: label.into(),
            state,
        }
    }
}

pub struct ButtonSetting {
    pub element: Element,
    pub label: String,
    pub on_click: Option<Box<dyn FnMut()>>,
    pub hover_anim: AnimValue,
}

impl ButtonSetting {
    pub fn new(element: Element, label: impl Into<String>) -> Self {
        Self {
            element,
            label: label.into(),
            on_click: None,
            hover_anim: AnimValue::fast(0.0),
        }
    }

    pub fn with_action(mut self, action: impl FnMut() + 'static) -> Self {
        self.on_click = Some(Box::new(action));
        self
    }
}

pub struct TextFieldSetting {
    pub element: Element,
    pub label: String,
    pub value: String,
}

impl TextFieldSetting {
    pub fn new(element: Element, label: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            element,
            label: label.into(),
            value: value.into(),
        }
    }
}

pub struct ColorSetting {
    pub element: Element,
    pub label: String,
    pub color: [f32; 4],
    pub alpha_enabled: bool,
    pub open: bool,
    pub open_anim: AnimValue,
    pub hex_buf: String,
}

impl ColorSetting {
    pub fn new(element: Element, label: impl Into<String>, color: [f32; 4]) -> Self {
        let hex_buf = format_hex(color, true);
        Self {
            element,
            label: label.into(),
            color,
            alpha_enabled: true,
            open: false,
            open_anim: AnimValue::smooth(0.0),
            hex_buf,
        }
    }

    pub fn with_alpha(mut self, enabled: bool) -> Self {
        self.alpha_enabled = enabled;
        if !enabled {
            self.color[3] = 1.0;
        }
        self.hex_buf = format_hex(self.color, enabled);
        self
    }
}

pub fn format_hex(c: [f32; 4], with_alpha: bool) -> String {
    let mut out = String::with_capacity(if with_alpha { 9 } else { 7 });
    write_hex_into(&mut out, c, with_alpha);
    out
}

pub fn write_hex_into(out: &mut String, c: [f32; 4], with_alpha: bool) {
    use std::fmt::Write;
    out.clear();
    let r = (c[0].clamp(0.0, 1.0) * 255.0).round() as u8;
    let g = (c[1].clamp(0.0, 1.0) * 255.0).round() as u8;
    let b = (c[2].clamp(0.0, 1.0) * 255.0).round() as u8;
    if with_alpha {
        let a = (c[3].clamp(0.0, 1.0) * 255.0).round() as u8;
        let _ = write!(out, "#{r:02X}{g:02X}{b:02X}{a:02X}");
    } else {
        let _ = write!(out, "#{r:02X}{g:02X}{b:02X}");
    }
}

pub fn parse_hex(s: &str, with_alpha: bool) -> Option<[f32; 4]> {
    let h = s.trim().trim_start_matches('#');
    if !h.is_ascii() {
        return None;
    }
    if h.len() == 6 {
        let r = u8::from_str_radix(&h[0..2], 16).ok()? as f32 / 255.0;
        let g = u8::from_str_radix(&h[2..4], 16).ok()? as f32 / 255.0;
        let b = u8::from_str_radix(&h[4..6], 16).ok()? as f32 / 255.0;
        return Some([r, g, b, 1.0]);
    }
    if with_alpha && h.len() == 8 {
        let r = u8::from_str_radix(&h[0..2], 16).ok()? as f32 / 255.0;
        let g = u8::from_str_radix(&h[2..4], 16).ok()? as f32 / 255.0;
        let b = u8::from_str_radix(&h[4..6], 16).ok()? as f32 / 255.0;
        let a = u8::from_str_radix(&h[6..8], 16).ok()? as f32 / 255.0;
        return Some([r, g, b, a]);
    }
    None
}
