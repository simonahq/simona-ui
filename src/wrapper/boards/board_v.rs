use crate::wrapper::boards::{Board, BoardDirection, BoardOptions};
use crate::wrapper::element::Element;

/// Creates a vertical board (unbounded horizontally by default, `max_in_row: None`).
pub fn board_v(element: Element, name: impl Into<String>) -> Board {
    Board::new(
        element,
        name,
        BoardDirection::Vertical,
        BoardOptions::vertical_default(),
    )
}

pub fn board_v_with_options(
    element: Element,
    name: impl Into<String>,
    options: BoardOptions,
) -> Board {
    Board::new(element, name, BoardDirection::Vertical, options)
}
