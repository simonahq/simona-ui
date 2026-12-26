//! Zero-allocation streaming line tokenizer interface for syntax-highlighted code surfaces.

pub mod lua;

pub use lua::{LUA_TOKENIZER, LuaTokenizer};

/// Semantic token category mapped to a palette color by the renderer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    Plain,
    Keyword,
    Builtin,
    String,
    Number,
    Comment,
    Function,
    Operator,
}

/// Borrowed token slice referencing the input line with zero heap allocations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TokenSpan<'a> {
    pub kind: TokenKind,
    pub text: &'a str,
}

/// Streaming per-line syntax tokenizer interface.
///
/// Implementations emit contiguous borrowed [`TokenSpan`]s for `line` without heap allocations
/// and return the updated multi-line block-comment state for the following line.
pub trait SyntaxTokenizer: Sync {
    fn tokenize_line<'a>(
        &self,
        line: &'a str,
        in_block_comment: bool,
        emit: &mut dyn FnMut(TokenSpan<'a>),
    ) -> bool;
}

/// Pass-through tokenizer that emits each non-empty line as [`TokenKind::Plain`].
#[derive(Debug, Clone, Copy, Default)]
pub struct PlainTokenizer;

/// Shared static instance of [`PlainTokenizer`].
pub static PLAIN_TOKENIZER: PlainTokenizer = PlainTokenizer;

impl SyntaxTokenizer for PlainTokenizer {
    fn tokenize_line<'a>(
        &self,
        line: &'a str,
        _in_block_comment: bool,
        emit: &mut dyn FnMut(TokenSpan<'a>),
    ) -> bool {
        if !line.is_empty() {
            emit(TokenSpan {
                kind: TokenKind::Plain,
                text: line,
            });
        }
        false
    }
}

/// Built-in syntax highlighting language presets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SyntaxLanguage {
    #[default]
    Plain,
    Lua,
}

impl SyntaxLanguage {
    /// Returns the built-in static [`SyntaxTokenizer`] for this preset.
    #[inline]
    pub const fn tokenizer(self) -> &'static dyn SyntaxTokenizer {
        match self {
            Self::Plain => &PLAIN_TOKENIZER,
            Self::Lua => &LUA_TOKENIZER,
        }
    }
}

/// Tokenizes a single line using a built-in [`SyntaxLanguage`] preset.
/// Returns the updated `in_block_comment` state for the next line.
pub fn for_each_token<'a>(
    line: &'a str,
    lang: SyntaxLanguage,
    in_block_comment: bool,
    mut emit: impl FnMut(TokenSpan<'a>),
) -> bool {
    lang.tokenizer()
        .tokenize_line(line, in_block_comment, &mut emit)
}
