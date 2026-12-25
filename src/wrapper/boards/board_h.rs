use crate::wrapper::boards::{Board, BoardDirection, BoardOptions};
use crate::wrapper::element::Element;

/// Creates a horizontal board (unbounded vertically by default, `max_in_col: None`).
pub fn board_h(element: Element, name: impl Into<String>) -> Board {
    Board::new(
        element,
        name,
        BoardDirection::Horizontal,
        BoardOptions::horizontal_default(),
    )
}

pub fn board_h_with_options(
    element: Element,
    name: impl Into<String>,
    options: BoardOptions,
) -> Board {
    Board::new(element, name, BoardDirection::Horizontal, options)
}
