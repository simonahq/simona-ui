//! Lua / Luau streaming line tokenizer implementing [`SyntaxTokenizer`].

use super::{SyntaxTokenizer, TokenKind, TokenSpan};

/// Zero-allocation streaming tokenizer for Lua / Luau syntax.
#[derive(Debug, Clone, Copy, Default)]
pub struct LuaTokenizer;

/// Shared static instance of [`LuaTokenizer`].
pub static LUA_TOKENIZER: LuaTokenizer = LuaTokenizer;

impl SyntaxTokenizer for LuaTokenizer {
    fn tokenize_line<'a>(
        &self,
        line: &'a str,
        in_block_comment: bool,
        emit: &mut dyn FnMut(TokenSpan<'a>),
    ) -> bool {
        tokenize_lua_line(line, in_block_comment, emit)
    }
}

fn tokenize_lua_line<'a>(
    line: &'a str,
    mut in_block_comment: bool,
    emit: &mut dyn FnMut(TokenSpan<'a>),
) -> bool {
    let bytes = line.as_bytes();
    let len = bytes.len();
    let mut i = 0;

    if in_block_comment {
        if let Some(close) = find_subslice(bytes, b"]]") {
            let end = close + 2;
            emit(TokenSpan {
                kind: TokenKind::Comment,
                text: &line[..end],
            });
            i = end;
            in_block_comment = false;
        } else {
            if !line.is_empty() {
                emit(TokenSpan {
                    kind: TokenKind::Comment,
                    text: line,
                });
            }
            return true;
        }
    }

    while i < len {
        let b = bytes[i];

        if matches!(b, b' ' | b'\t' | b'\r') {
            let start = i;
            while i < len && matches!(bytes[i], b' ' | b'\t' | b'\r') {
                i += 1;
            }
            emit(TokenSpan {
                kind: TokenKind::Plain,
                text: &line[start..i],
            });
            continue;
        }

        if b == b'-' && i + 1 < len && bytes[i + 1] == b'-' {
            if i + 3 < len && bytes[i + 2] == b'[' && bytes[i + 3] == b'[' {
                if let Some(rel_close) = find_subslice(&bytes[i + 4..], b"]]") {
                    let end = i + 4 + rel_close + 2;
                    emit(TokenSpan {
                        kind: TokenKind::Comment,
                        text: &line[i..end],
                    });
                    i = end;
                    continue;
                }
                emit(TokenSpan {
                    kind: TokenKind::Comment,
                    text: &line[i..],
                });
                return true;
            }
            emit(TokenSpan {
                kind: TokenKind::Comment,
                text: &line[i..],
            });
            return false;
        }

        if matches!(b, b'"' | b'\'' | b'`') {
            let quote = b;
            let start = i;
            i += 1;
            while i < len {
                if bytes[i] == b'\\' && i + 1 < len {
                    i += 2;
                    continue;
                }
                if bytes[i] == quote {
                    i += 1;
                    break;
                }
                i += 1;
            }
            emit(TokenSpan {
                kind: TokenKind::String,
                text: &line[start..i],
            });
            continue;
        }

        if b.is_ascii_digit() || (b == b'.' && i + 1 < len && bytes[i + 1].is_ascii_digit()) {
            let start = i;
            if b == b'0' && i + 1 < len && matches!(bytes[i + 1], b'x' | b'X' | b'b' | b'B') {
                i += 2;
                while i < len && (bytes[i].is_ascii_hexdigit() || bytes[i] == b'_') {
                    i += 1;
                }
            } else {
                while i < len
                    && (bytes[i].is_ascii_digit()
                        || matches!(bytes[i], b'.' | b'_' | b'e' | b'E'))
                {
                    if bytes[i] == b'.' && bytes.get(i + 1) == Some(&b'.') {
                        break;
                    }
                    if matches!(bytes[i], b'e' | b'E')
                        && i + 1 < len
                        && matches!(bytes[i + 1], b'+' | b'-')
                    {
                        i += 2;
                        continue;
                    }
                    i += 1;
                }
            }
            emit(TokenSpan {
                kind: TokenKind::Number,
                text: &line[start..i],
            });
            continue;
        }

        if b.is_ascii_alphabetic() || b == b'_' {
            let start = i;
            while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let ident = &line[start..i];
            let mut look = i;
            while look < len && bytes[look] == b' ' {
                look += 1;
            }
            let is_call = look < len && matches!(bytes[look], b'(' | b'{' | b'"' | b'\'');
            let kind = if is_lua_keyword(ident) {
                TokenKind::Keyword
            } else if is_lua_builtin(ident) {
                TokenKind::Builtin
            } else if is_call {
                TokenKind::Function
            } else {
                TokenKind::Plain
            };
            emit(TokenSpan { kind, text: ident });
            continue;
        }

        if is_lua_operator(b) {
            let start = i;
            i += 1;
            while i < len && is_lua_operator(bytes[i]) {
                if bytes[i] == b'-' && i + 1 < len && bytes[i + 1] == b'-' {
                    break;
                }
                if bytes[i] == b'.' && bytes.get(i + 1).is_some_and(u8::is_ascii_digit) {
                    break;
                }
                i += 1;
            }
            emit(TokenSpan {
                kind: TokenKind::Operator,
                text: &line[start..i],
            });
            continue;
        }

        let ch_len = line[i..].chars().next().map_or(1, char::len_utf8);
        emit(TokenSpan {
            kind: TokenKind::Plain,
            text: &line[i..i + ch_len],
        });
        i += ch_len;
    }

    in_block_comment
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

#[inline]
const fn is_lua_operator(b: u8) -> bool {
    matches!(
        b,
        b'+' | b'-'
            | b'*'
            | b'/'
            | b'%'
            | b'^'
            | b'#'
            | b'='
            | b'~'
            | b'<'
            | b'>'
            | b'('
            | b')'
            | b'{'
            | b'}'
            | b'['
            | b']'
            | b';'
            | b':'
            | b','
            | b'.'
    )
}

fn is_lua_keyword(word: &str) -> bool {
    matches!(
        word,
        "and"
            | "break"
            | "continue"
            | "do"
            | "else"
            | "elseif"
            | "end"
            | "export"
            | "false"
            | "for"
            | "function"
            | "if"
            | "in"
            | "local"
            | "nil"
            | "not"
            | "or"
            | "repeat"
            | "return"
            | "self"
            | "then"
            | "true"
            | "type"
            | "typeof"
            | "until"
            | "while"
    )
}

fn is_lua_builtin(word: &str) -> bool {
    matches!(
        word,
        "assert"
            | "bit32"
            | "buffer"
            | "Color3"
            | "CFrame"
            | "coroutine"
            | "debug"
            | "Enum"
            | "error"
            | "game"
            | "getmetatable"
            | "Instance"
            | "ipairs"
            | "math"
            | "next"
            | "os"
            | "pairs"
            | "pcall"
            | "print"
            | "rawequal"
            | "rawget"
            | "rawlen"
            | "rawset"
            | "require"
            | "script"
            | "select"
            | "setmetatable"
            | "string"
            | "table"
            | "task"
            | "tonumber"
            | "tostring"
            | "UDim2"
            | "utf8"
            | "Vector2"
            | "Vector3"
            | "warn"
            | "workspace"
            | "xpcall"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::syntax::{SyntaxLanguage, for_each_token};

    #[test]
    fn lua_tokenizer_classifies_keywords_strings_numbers_and_comments() {
        let mut tokens = Vec::new();
        let in_block = for_each_token(
            "local x = 42 + math.sin(\"hi\") -- note",
            SyntaxLanguage::Lua,
            false,
            |t| tokens.push((t.kind, t.text)),
        );
        assert!(!in_block);
        assert!(tokens.contains(&(TokenKind::Keyword, "local")));
        assert!(tokens.contains(&(TokenKind::Number, "42")));
        assert!(tokens.contains(&(TokenKind::Builtin, "math")));
        assert!(tokens.contains(&(TokenKind::Function, "sin")));
        assert!(tokens.contains(&(TokenKind::String, "\"hi\"")));
        assert!(tokens.contains(&(TokenKind::Comment, "-- note")));
    }

    #[test]
    fn lua_tokenizer_tracks_multiline_block_comments() {
        let mut t1 = Vec::new();
        let state1 = for_each_token("local a = 1 --[[ open", SyntaxLanguage::Lua, false, |t| {
            t1.push((t.kind, t.text));
        });
        assert!(state1);
        assert!(t1.contains(&(TokenKind::Comment, "--[[ open")));

        let mut t2 = Vec::new();
        let state2 =
            for_each_token("still comment ]] local b = 2", SyntaxLanguage::Lua, state1, |t| {
                t2.push((t.kind, t.text));
            });
        assert!(!state2);
        assert!(t2.contains(&(TokenKind::Comment, "still comment ]]")));
        assert!(t2.contains(&(TokenKind::Keyword, "local")));
    }

    #[test]
    fn lua_tokenizer_handles_concat_after_number_and_leading_dot_float() {
        let mut t1 = Vec::new();
        LUA_TOKENIZER.tokenize_line("42..\"px\"", false, &mut |t| t1.push((t.kind, t.text)));
        assert_eq!(
            t1,
            vec![
                (TokenKind::Number, "42"),
                (TokenKind::Operator, ".."),
                (TokenKind::String, "\"px\""),
            ]
        );

        let mut t2 = Vec::new();
        LUA_TOKENIZER.tokenize_line("foo(.5)", false, &mut |t| t2.push((t.kind, t.text)));
        assert_eq!(
            t2,
            vec![
                (TokenKind::Function, "foo"),
                (TokenKind::Operator, "("),
                (TokenKind::Number, ".5"),
                (TokenKind::Operator, ")"),
            ]
        );
    }

    #[test]
    fn lua_tokenizer_preserves_exact_line_text_without_gaps() {
        for line in ["0.2.0-20.2.0-2", "local s = \"привет 0.2.0-2\" -- коммент"] {
            let mut reconstructed = String::new();
            LUA_TOKENIZER.tokenize_line(line, false, &mut |t| reconstructed.push_str(t.text));
            assert_eq!(reconstructed, line);
        }
    }
}
