use crate::backend::syntax::{SyntaxLanguage, SyntaxTokenizer, TokenKind};
use crate::style::colors::SimonaTheme;

/// Color palette for semantic syntax token categories derived strictly from `SimonaTheme`.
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
    pub active_line: [f32; 4],
}

impl SyntaxPalette {
    /// Builds a semantic syntax palette derived from `theme` roles without language-specific colors.
    pub const fn from_theme(theme: &SimonaTheme) -> Self {
        let hover = theme.hover;
        Self {
            plain: theme.text_primary,
            keyword: theme.text_accent,
            builtin: theme.warn,
            string: theme.secondary,
            number: theme.tertiary,
            comment: theme.text_muted,
            function: theme.on_primary_container,
            operator: theme.text_muted,
            caret: theme.primary,
            active_line: [hover[0], hover[1], hover[2], hover[3] * 0.4],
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
#[derive(Clone, Copy)]
pub struct CodeEditorOptions<'a> {
    pub language: SyntaxLanguage,
    /// Optional custom tokenizer overriding `language` (e.g., Rust, C++, JSON, custom DSL).
    pub tokenizer: Option<&'a dyn SyntaxTokenizer>,
    pub show_line_numbers: bool,
}

impl std::fmt::Debug for CodeEditorOptions<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CodeEditorOptions")
            .field("language", &self.language)
            .field("has_custom_tokenizer", &self.tokenizer.is_some())
            .field("show_line_numbers", &self.show_line_numbers)
            .finish()
    }
}

impl Default for CodeEditorOptions<'_> {
    fn default() -> Self {
        Self {
            language: SyntaxLanguage::Plain,
            tokenizer: None,
            show_line_numbers: true,
        }
    }
}

impl<'a> CodeEditorOptions<'a> {
    /// Creates options configured with a custom [`SyntaxTokenizer`].
    pub const fn with_tokenizer(tokenizer: &'a dyn SyntaxTokenizer) -> Self {
        Self {
            language: SyntaxLanguage::Plain,
            tokenizer: Some(tokenizer),
            show_line_numbers: true,
        }
    }

    /// Resolves the active tokenizer, returning `None` when plain unhighlighted rendering is requested.
    #[inline]
    pub const fn resolved_tokenizer(&self) -> Option<&'a dyn SyntaxTokenizer> {
        if let Some(tok) = self.tokenizer {
            Some(tok)
        } else {
            match self.language {
                SyntaxLanguage::Plain => None,
                SyntaxLanguage::Lua => Some(SyntaxLanguage::Lua.tokenizer()),
            }
        }
    }
}
