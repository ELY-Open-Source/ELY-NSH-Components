//! Comment lexers for the languages with no lexer crate here: Swift, TOML and YAML; each skips its strings so a comment marker inside one is text.

/// What a comment is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Line,
    Block,
    Doc,
    /// A block comment that never ends.
    Open,
}

/// A comment: its byte range and kind.
#[derive(Debug, PartialEq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
    pub kind: Kind,
}

/// A cursor over a text's bytes; every delimiter these languages use is ASCII, so byte steps never split one.
struct Cursor<'t> {
    b: &'t [u8],
    i: usize,
    spans: Vec<Span>,
}

impl Cursor<'_> {
    fn at(&self, s: &str) -> bool {
        self.b[self.i..].starts_with(s.as_bytes())
    }

    fn line_end(&self) -> usize {
        self.b[self.i..]
            .iter()
            .position(|&c| c == b'\n')
            .map_or(self.b.len(), |n| self.i + n)
    }

    fn push(&mut self, start: usize, end: usize, kind: Kind) {
        self.spans.push(Span { start, end, kind });
    }
}

/// Swift: `//` and nested `/* */` comments (`///` and `/** */` are doc comments), outside string literals (`"…"`, `"""…"""`, raw `#"…"#`, interpolations `\(…)` included) and `#/…/#` regex literals.
pub fn swift(text: &str) -> Vec<Span> {
    let mut cursor = Cursor {
        b: text.as_bytes(),
        i: 0,
        spans: Vec::new(),
    };
    swift_code(&mut cursor, false);
    cursor.spans
}

/// Swift code up to the end, or up to the `)` closing an interpolation when `interpolation`.
fn swift_code(c: &mut Cursor, interpolation: bool) {
    let mut depth = 0usize;
    while c.i < c.b.len() {
        if c.at("//") {
            let (start, end) = (c.i, c.line_end());
            let kind = if c.at("///") { Kind::Doc } else { Kind::Line };
            c.push(start, end, kind);
            c.i = end;
            continue;
        }
        if c.at("/*") {
            swift_block(c);
            continue;
        }
        match c.b[c.i] {
            b'#' => {
                let hashes = c.b[c.i..].iter().take_while(|&&b| b == b'#').count();
                c.i += hashes;
                match c.b.get(c.i) {
                    Some(b'"') => swift_string(c, hashes),
                    Some(b'/') => {
                        c.i += 1;
                        swift_regex(c, hashes);
                    }
                    _ => {}
                }
            }
            b'"' => swift_string(c, 0),
            b'(' if interpolation => {
                depth += 1;
                c.i += 1;
            }
            b')' if interpolation => {
                c.i += 1;
                if depth == 0 {
                    return;
                }
                depth -= 1;
            }
            _ => c.i += 1,
        }
    }
}

/// A block comment from `/*`, nesting as Swift's do.
fn swift_block(c: &mut Cursor) {
    let start = c.i;
    let kind = if c.at("/**") && !c.at("/**/") {
        Kind::Doc
    } else {
        Kind::Block
    };
    c.i += 2;
    let mut depth = 1;
    while c.i < c.b.len() {
        if c.at("/*") {
            depth += 1;
            c.i += 2;
        } else if c.at("*/") {
            depth -= 1;
            c.i += 2;
            if depth == 0 {
                c.push(start, c.i, kind);
                return;
            }
        } else {
            c.i += 1;
        }
    }
    c.push(start, c.b.len(), Kind::Open);
}

/// A string literal from its opening quote, after `hashes` `#`s.
fn swift_string(c: &mut Cursor, hashes: usize) {
    let multiline = c.at("\"\"\"");
    c.i += if multiline { 3 } else { 1 };
    let pounds = "#".repeat(hashes);
    let close = format!("{}{pounds}", if multiline { "\"\"\"" } else { "\"" });
    let escape = format!("\\{pounds}");
    while c.i < c.b.len() {
        if c.at(&escape) {
            c.i += escape.len();
            if c.b.get(c.i) == Some(&b'(') {
                c.i += 1;
                swift_code(c, true);
            } else {
                c.i += 1;
            }
        } else if c.at(&close) {
            c.i += close.len();
            return;
        } else if !multiline && c.b[c.i] == b'\n' {
            return;
        } else {
            c.i += 1;
        }
    }
}

/// An extended regex literal after its `#…#/`, up to `/` and the same `#`s.
fn swift_regex(c: &mut Cursor, hashes: usize) {
    let close = format!("/{}", "#".repeat(hashes));
    while c.i < c.b.len() {
        if c.b[c.i] == b'\\' {
            c.i += 2;
        } else if c.at(&close) {
            c.i += close.len();
            return;
        } else {
            c.i += 1;
        }
    }
}

/// TOML: `#` comments outside basic, literal and multi-line strings.
pub fn toml(text: &str) -> Vec<Span> {
    let mut c = Cursor {
        b: text.as_bytes(),
        i: 0,
        spans: Vec::new(),
    };
    while c.i < c.b.len() {
        let (quote, escapes) = match c.b[c.i] {
            b'#' => {
                let (start, end) = (c.i, c.line_end());
                c.push(start, end, Kind::Line);
                c.i = end;
                continue;
            }
            b'"' => ("\"", true),
            b'\'' => ("'", false),
            _ => {
                c.i += 1;
                continue;
            }
        };
        let multiline = c.at(&quote.repeat(3));
        let close = if multiline {
            quote.repeat(3)
        } else {
            quote.to_string()
        };
        c.i += close.len();
        while c.i < c.b.len() {
            if escapes && c.b[c.i] == b'\\' {
                c.i += 2;
            } else if c.at(&close) {
                c.i += close.len();
                while multiline && c.at(quote) && !c.at(&close) {
                    c.i += 1;
                }
                break;
            } else if !multiline && c.b[c.i] == b'\n' {
                break;
            } else {
                c.i += 1;
            }
        }
    }
    c.spans
}

/// YAML: `#` comments at a line's start or after a space, outside quoted scalars (which may span lines) and block scalars (`|`, `>`).
pub fn yaml(text: &str) -> Vec<Span> {
    let mut spans = Vec::new();
    let mut quote: Option<u8> = None;
    let mut block: Option<BlockScalar> = None;
    let mut offset = 0;
    for line in text.split_inclusive('\n') {
        let start = offset;
        offset += line.len();
        let b = line.trim_end_matches(['\n', '\r']).as_bytes();
        let indent = b.iter().take_while(|&&c| c == b' ').count();
        if let Some(scalar) = &mut block {
            let blank = b.iter().all(|&c| c == b' ' || c == b'\t');
            match scalar.content {
                _ if blank => continue,
                Some(content) if indent >= content => continue,
                None if indent > scalar.parent => {
                    scalar.content = Some(indent);
                    continue;
                }
                _ => block = None,
            }
        }
        let mut content_end = b.len();
        let mut j = 0;
        while j < b.len() {
            match quote {
                Some(b'\'') if b[j..].starts_with(b"''") => j += 2,
                Some(b'"') if b[j] == b'\\' => j += 2,
                Some(q) if b[j] == q => {
                    quote = None;
                    j += 1;
                }
                Some(_) => j += 1,
                None => {
                    let after_space = j == 0 || b[j - 1] == b' ' || b[j - 1] == b'\t';
                    if b[j] == b'#' && after_space {
                        spans.push(Span {
                            start: start + j,
                            end: start + b.len(),
                            kind: Kind::Line,
                        });
                        content_end = j;
                        break;
                    }
                    let opens = j == 0 || j == indent || b" \t[{,".contains(&b[j - 1]);
                    if (b[j] == b'\'' || b[j] == b'"') && opens {
                        quote = Some(b[j]);
                    }
                    j += 1;
                }
            }
        }
        if quote.is_none() {
            block = block_header(&b[..content_end], indent);
        }
    }
    spans
}

/// A block scalar's lines: blank ones, and those indented `content` or more; without an indentation indicator `content` is the first non-blank line's indentation, which must exceed `parent`'s.
struct BlockScalar {
    parent: usize,
    content: Option<usize>,
}

/// The block scalar a line's content opens when it ends with a header: `|` or `>` with optional chomping (`-`, `+`) and indentation (`1`–`9`) indicators.
fn block_header(content: &[u8], indent: usize) -> Option<BlockScalar> {
    let text = String::from_utf8_lossy(content);
    let text = text.trim_end();
    let token = text.rsplit([' ', '\t']).next().unwrap_or_default();
    let mut chars = token.chars();
    if !matches!(chars.next(), Some('|' | '>')) {
        return None;
    }
    let rest: String = chars.collect();
    let digits: Vec<char> = rest.chars().filter(char::is_ascii_digit).collect();
    let valid = rest.chars().all(|c| matches!(c, '-' | '+' | '1'..='9'))
        && digits.len() <= 1
        && rest.chars().filter(|c| matches!(c, '-' | '+')).count() <= 1;
    if !valid {
        return None;
    }
    let parent = parent_column(text, indent, token.len())?;
    Some(BlockScalar {
        parent,
        content: digits
            .first()
            .and_then(|d| d.to_digit(10))
            .map(|d| parent + d as usize),
    })
}

/// The indentation of the node a header line's block scalar belongs to: the column of its mapping key, else of its sequence entry's `-`, else the line's; `None` when the header does not start the node, as in a plain scalar `a: x |`.
fn parent_column(text: &str, indent: usize, token: usize) -> Option<usize> {
    let b = text.as_bytes();
    let mut at = indent;
    let mut dash = None;
    while b[at..].starts_with(b"- ") {
        dash = Some(at);
        at += 2;
        while b.get(at) == Some(&b' ') {
            at += 1;
        }
    }
    let before = text[at.min(text.len() - token)..text.len() - token].trim_end();
    if before.ends_with(':') {
        Some(at)
    } else if before.is_empty() {
        Some(dash.unwrap_or(indent))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(spans: &[Span], text: &str) -> Vec<(String, Kind)> {
        spans
            .iter()
            .map(|s| (text[s.start..s.end].to_string(), s.kind))
            .collect()
    }

    fn yaml_comments(text: &str) -> Vec<String> {
        kinds(&yaml(text), text)
            .into_iter()
            .map(|(comment, _)| comment)
            .collect()
    }

    #[test]
    fn r01_3_a_block_scalar_ends_where_its_content_indentation_ends() {
        let actions = concat!(
            "steps:\n",
            "  - run: |\n",
            "      echo one\n",
            "\n",
            "      # in the script\n",
            "    # first\n",
            "    # second\n",
            "    shell: bash\n",
        );
        assert_eq!(yaml_comments(actions), ["# first", "# second"]);
        let explicit = "a: |2\n    # text past the indicator\n  # text\n# top\n";
        assert_eq!(yaml_comments(explicit), ["# top"]);
        let nested = "  - run: |2\n        # text\n      # text\n    # out\n";
        assert_eq!(yaml_comments(nested), ["# out"]);
        let gap = "a: |\n  one\n\n   \n  # text\n# top\n";
        assert_eq!(yaml_comments(gap), ["# top"]);
        let deeper_first = "a: >-\n    one\n  # out, less than the first line\n";
        assert_eq!(
            yaml_comments(deeper_first),
            ["# out, less than the first line"]
        );
        let at_end = "a: >\n  # text\n  # text\n\n";
        assert!(yaml_comments(at_end).is_empty());
        let at_end_unterminated = "a: |+\n  # text";
        assert!(yaml_comments(at_end_unterminated).is_empty());
        let empty = "a: |\nb: 1 # yes\n";
        assert_eq!(yaml_comments(empty), ["# yes"]);
        let sequence = "- |\n  # text\n# top\n";
        assert_eq!(yaml_comments(sequence), ["# top"]);
        let commented = "a: |-2 # yes\n    # text\n  # text\n";
        assert_eq!(yaml_comments(commented), ["# yes"]);
        let not_a_header = "a: x |\n  # yes\n";
        assert_eq!(yaml_comments(not_a_header), ["# yes"]);
    }

    #[test]
    fn review2_7_swift_strings_of_every_form_hide_comment_markers() {
        let text = concat!(
            "let a = \"/*\"\n",
            "let b = #\"/* \\(x) \"# + ##\"\"#/*\"##\n",
            "let c = \"\"\"\n  /* still text\n  \"\"\"\n",
            "let d = \"\\(f(\"/*\")) /*\"\n",
            "let e = #/a\\/*b/#\n",
            "#if DEBUG\n#endif\n",
        );
        assert!(swift(text).is_empty(), "{:?}", swift(text));
    }

    #[test]
    fn swift_comments_of_every_form_are_found() {
        let text = concat!(
            "let a = 1 /* one\n two */\n",
            "/// Doc.\n",
            "// plain\n",
            "/** Doc\n block */\n",
            "/* outer /* inner */ still */\n",
            "let d = \"\\(f(/* in */ 1))\"\n",
            "/* open\n",
        );
        assert_eq!(
            kinds(&swift(text), text),
            [
                ("/* one\n two */".to_string(), Kind::Block),
                ("/// Doc.".to_string(), Kind::Doc),
                ("// plain".to_string(), Kind::Line),
                ("/** Doc\n block */".to_string(), Kind::Doc),
                ("/* outer /* inner */ still */".to_string(), Kind::Block),
                ("/* in */".to_string(), Kind::Block),
                ("/* open\n".to_string(), Kind::Open),
            ]
        );
    }

    #[test]
    fn toml_strings_hide_hashes_and_comments_are_found() {
        let text = concat!(
            "a = \"# no\" # yes\n",
            "b = 'c:\\# no'\n",
            "c = \"\"\"\n# no\n\\\"\"\" # no\n\"\"\"\n",
            "d = '''\n# no\n''''\n",
            "# also\n",
        );
        assert_eq!(
            kinds(&toml(text), text),
            [
                ("# yes".to_string(), Kind::Line),
                ("# also".to_string(), Kind::Line),
            ]
        );
    }

    #[test]
    fn yaml_scalars_hide_hashes_and_comments_are_found() {
        let text = concat!(
            "run: |\n  # no\n  # no\n\n  echo\n",
            "a: 'it''s # no' # yes\n",
            "b: \"x\\\" # no\" # yes\n",
            "c: don't # yes\n",
            "url: http://x#no\n",
            "d: >-\n  # no\n# top\n",
            "e: \"two\n  # no\" # yes\n",
            "- |\n    # no\n",
        );
        assert_eq!(
            kinds(&yaml(text), text),
            [
                ("# yes".to_string(), Kind::Line),
                ("# yes".to_string(), Kind::Line),
                ("# yes".to_string(), Kind::Line),
                ("# top".to_string(), Kind::Line),
                ("# yes".to_string(), Kind::Line),
            ]
        );
    }
}
