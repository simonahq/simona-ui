//! Physical key code enumeration and platform scancode / virtual-key conversions.

use imgui::Key;

macro_rules! define_physical_keys {
    ($( $variant:ident => ($imgui:ident, $vk:expr, $evdev:expr) ),* $(,)?) => {
        /// Layout-independent physical key codes mapped directly to [`imgui::Key`].
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        #[repr(u8)]
        pub enum PhysicalKey {
            $( $variant, )*
        }

        pub(super) const PHYSICAL_KEY_COUNT: usize = PhysicalKey::ALL.len();

        impl PhysicalKey {
            /// All variants in discriminant order, matching `key as usize`.
            pub(super) const ALL: &'static [Self] = &[ $( Self::$variant, )* ];

            /// Converts this physical key to the corresponding [`imgui::Key`].
            #[inline]
            pub const fn to_imgui_key(self) -> Key {
                match self {
                    $( Self::$variant => Key::$imgui, )*
                }
            }

            /// Maps a Win32 virtual key code (`VK_*`) to a [`PhysicalKey`].
            #[inline]
            pub const fn from_win32_vk(vk: u32) -> Option<Self> {
                match vk {
                    $( $vk => Some(Self::$variant), )*
                    _ => None,
                }
            }

            /// Maps a Linux `evdev` hardware scancode (`KEY_*`) to a [`PhysicalKey`].
            #[inline]
            pub const fn from_evdev_scancode(code: u32) -> Option<Self> {
                match code {
                    $( $evdev => Some(Self::$variant), )*
                    _ => None,
                }
            }
        }
    };
}

define_physical_keys! {
    A => (A, 0x41, 30),
    B => (B, 0x42, 48),
    C => (C, 0x43, 46),
    D => (D, 0x44, 32),
    E => (E, 0x45, 18),
    F => (F, 0x46, 33),
    G => (G, 0x47, 34),
    H => (H, 0x48, 35),
    I => (I, 0x49, 23),
    J => (J, 0x4A, 36),
    K => (K, 0x4B, 37),
    L => (L, 0x4C, 38),
    M => (M, 0x4D, 50),
    N => (N, 0x4E, 49),
    O => (O, 0x4F, 24),
    P => (P, 0x50, 25),
    Q => (Q, 0x51, 16),
    R => (R, 0x52, 19),
    S => (S, 0x53, 31),
    T => (T, 0x54, 20),
    U => (U, 0x55, 22),
    V => (V, 0x56, 47),
    W => (W, 0x57, 17),
    X => (X, 0x58, 45),
    Y => (Y, 0x59, 21),
    Z => (Z, 0x5A, 44),
    Digit0 => (Alpha0, 0x30, 11),
    Digit1 => (Alpha1, 0x31, 2),
    Digit2 => (Alpha2, 0x32, 3),
    Digit3 => (Alpha3, 0x33, 4),
    Digit4 => (Alpha4, 0x34, 5),
    Digit5 => (Alpha5, 0x35, 6),
    Digit6 => (Alpha6, 0x36, 7),
    Digit7 => (Alpha7, 0x37, 8),
    Digit8 => (Alpha8, 0x38, 9),
    Digit9 => (Alpha9, 0x39, 10),
    Enter => (Enter, 0x0D, 28),
    Escape => (Escape, 0x1B, 1),
    Backspace => (Backspace, 0x08, 14),
    Tab => (Tab, 0x09, 15),
    Space => (Space, 0x20, 57),
    Delete => (Delete, 0x2E, 111),
    Insert => (Insert, 0x2D, 110),
    Home => (Home, 0x24, 102),
    End => (End, 0x23, 107),
    PageUp => (PageUp, 0x21, 104),
    PageDown => (PageDown, 0x22, 109),
    Left => (LeftArrow, 0x25, 105),
    Right => (RightArrow, 0x27, 106),
    Up => (UpArrow, 0x26, 103),
    Down => (DownArrow, 0x28, 108),
    F1 => (F1, 0x70, 59),
    F2 => (F2, 0x71, 60),
    F3 => (F3, 0x72, 61),
    F4 => (F4, 0x73, 62),
    F5 => (F5, 0x74, 63),
    F6 => (F6, 0x75, 64),
    F7 => (F7, 0x76, 65),
    F8 => (F8, 0x77, 66),
    F9 => (F9, 0x78, 67),
    F10 => (F10, 0x79, 68),
    F11 => (F11, 0x7A, 87),
    F12 => (F12, 0x7B, 88),
    LeftCtrl => (LeftCtrl, 0xA2, 29),
    RightCtrl => (RightCtrl, 0xA3, 97),
    LeftShift => (LeftShift, 0xA0, 42),
    RightShift => (RightShift, 0xA1, 54),
    LeftAlt => (LeftAlt, 0xA4, 56),
    RightAlt => (RightAlt, 0xA5, 100),
    LeftSuper => (LeftSuper, 0x5B, 125),
    RightSuper => (RightSuper, 0x5C, 126),
}
