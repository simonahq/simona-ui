use crate::backend::syntax::{SyntaxLanguage, TokenKind};
use crate::style::colors::{SimonaTheme, hex};

/// Color palette for syntax token categories derived from `SimonaTheme`.
#[derive(Debug, Clone, Copy)]
pub struct SyntaxPalette {
    pub plain: [f32; 4],
    pub keyword: [f32; 4],
    pub builtin: [f32; 4],
    pub string: [f32; 4],
    pub number: [f32; 4],
    pub comment: [f32; 4],
    pub function: [f32; 4],
    pub operator: [f32; 4],
    pub caret: [f32; 4],
}

impl SyntaxPalette {
    /// Builds a high-contrast syntax palette harmonized with `theme`.
    pub const fn from_theme(theme: &SimonaTheme) -> Self {
        Self {
            plain: theme.on_surface,
            keyword: hex(0xC4B5FD, 1.0),
            builtin: theme.warn,
            string: hex(0x6EE7B7, 1.0),
            number: hex(0xFDBA74, 1.0),
            comment: theme.outline,
            function: hex(0x93C5FD, 1.0),
            operator: theme.on_surface_variant,
            caret: theme.primary,
        }
    }

    #[inline]
    pub const fn color_for(&self, kind: TokenKind) -> [f32; 4] {
        match kind {
            TokenKind::Plain => self.plain,
            TokenKind::Keyword => self.keyword,
            TokenKind::Builtin => self.builtin,
            TokenKind::String => self.string,
            TokenKind::Number => self.number,
            TokenKind::Comment => self.comment,
            TokenKind::Function => self.function,
            TokenKind::Operator => self.operator,
        }
    }
}

/// Configuration for `draw_code_editor`.
#[derive(Debug, Clone, Copy)]
pub struct CodeEditorOptions {
    pub language: SyntaxLanguage,
    pub show_line_numbers: bool,
}

impl Default for CodeEditorOptions {
    fn default() -> Self {
        Self {
            language: SyntaxLanguage::Plain,
            show_line_numbers: true,
        }
    }
}
