pub mod board_h;
pub mod board_v;

use crate::wrapper::element::{Element, Widget};
use imgui::Ui;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoardDirection {
    Vertical,
    Horizontal,
}

/// Layout limits for a board (`None` = unbounded on that axis).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BoardOptions {
    /// Maximum items per row.
    pub max_in_row: Option<usize>,
    /// Maximum items per column.
    pub max_in_col: Option<usize>,
}

impl BoardOptions {
    pub const fn horizontal_default() -> Self {
        Self {
            max_in_row: None,
            max_in_col: None,
        }
    }

    pub const fn vertical_default() -> Self {
        Self {
            max_in_row: None,
            max_in_col: None,
        }
    }
}

/// Container widget that lays out child widgets in rows or columns.
pub struct Board {
    pub element: Element,
    pub name: String,
    pub direction: BoardDirection,
    pub options: BoardOptions,
    pub items: Vec<Box<dyn Widget>>,
}

impl Board {
    pub fn new(
        element: Element,
        name: impl Into<String>,
        direction: BoardDirection,
        options: BoardOptions,
    ) -> Self {
        Self {
            element,
            name: name.into(),
            direction,
            options,
            items: Vec::new(),
        }
    }

    pub fn push(&mut self, widget: impl Widget + 'static) {
        self.items.push(Box::new(widget));
    }
}

impl Widget for Board {
    fn element(&self) -> &Element {
        &self.element
    }

    fn element_mut(&mut self) -> &mut Element {
        &mut self.element
    }

    fn draw(&mut self, ui: &Ui) {
        let _id = ui.push_id_usize(self.element.id.0 as usize);
        let size = [self.element.width, self.element.height];

        ui.child_window("##board_body").size(size).border(false).build(|| {
            match self.direction {
                BoardDirection::Horizontal => {
                    let row_limit = self.options.max_in_row;
                    let col_limit = self.options.max_in_col;
                    let mut col = 0usize;
                    let mut row = 0usize;

                    for item in &mut self.items {
                        if let Some(max_c) = col_limit {
                            if row >= max_c {
                                break;
                            }
                        }
                        if col > 0 {
                            ui.same_line();
                        }
                        item.draw(ui);
                        col += 1;
                        if let Some(max_r) = row_limit {
                            if col >= max_r {
                                col = 0;
                                row += 1;
                            }
                        }
                    }
                }
                BoardDirection::Vertical => {
                    let col_limit = self.options.max_in_col;
                    let row_limit = self.options.max_in_row;

                    let Some(per_col) = col_limit else {
                        for item in &mut self.items {
                            item.draw(ui);
                        }
                        return;
                    };

                    if per_col == 0 {
                        return;
                    }

                    let mut cols = self.items.chunks_mut(per_col);
                    let mut col_idx = 0usize;
                    while let Some(chunk) = cols.next() {
                        if let Some(max_r) = row_limit {
                            if col_idx >= max_r {
                                break;
                            }
                        }
                        if col_idx > 0 {
                            ui.same_line();
                        }
                        let group = ui.begin_group();
                        for item in chunk {
                            item.draw(ui);
                        }
                        group.end();
                        col_idx += 1;
                    }
                }
            }
        });
    }
}
