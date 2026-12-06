//! Comments longer than one line, found by each language's own lexer; doc comments are exempt.

use crate::lexers::{Kind, Span};
use ra_ap_rustc_lexer::{FrontmatterAllowed, TokenKind, tokenize};
use std::path::Path;

/// Line numbers of byte offsets in a text.
struct Lines(Vec<usize>);

impl Lines {
    fn new(text: &str) -> Lines {
        Lines(text.match_indices('\n').map(|(i, _)| i).collect())
    }

    /// The 1-based line of byte `offset`.
    fn of(&self, offset: usize) -> usize {
        self.0.partition_point(|&n| n < offset) + 1
    }
}

/// Runs of line comments on consecutive lines, with nothing but whitespace between them.
#[derive(Default)]
struct Runs {
    open: Option<(usize, usize)>,
    problems: Vec<String>,
}

impl Runs {
    /// A line comment on `line`; `adjacent`: only whitespace separates it from the previous comment.
    fn line_comment(&mut self, line: usize, adjacent: bool) {
        self.open = match self.open {
            Some((start, last)) if adjacent && line == last + 1 => Some((start, line)),
            _ => {
                self.close();
                Some((line, line))
            }
        };
    }

    fn close(&mut self) {
        if let Some((start, last)) = self.open.take()
            && last > start
        {
            self.problems
                .push(format!("{start}: a comment of {} lines", last - start + 1));
        }
    }

    fn block(&mut self, start: usize, end: usize) {
        self.close();
        if end > start {
            self.problems.push(format!(
                "{start}: a block comment of {} lines",
                end - start + 1
            ));
        }
    }

    fn finish(mut self) -> Vec<String> {
        self.close();
        self.problems
    }
}

/// Rust, through rustc's own lexer: `///`, `//!`, `/** */` and `/*! */` are doc comments.
pub fn rust(text: &str) -> Vec<String> {
    let lines = Lines::new(text);
    let mut runs = Runs::default();
    let mut offset = 0;
    let mut adjacent = false;
    for token in tokenize(text, FrontmatterAllowed::No) {
        let end = offset + token.len as usize;
        match token.kind {
            TokenKind::LineComment { doc_style: None } => {
                runs.line_comment(lines.of(offset), adjacent);
                adjacent = true;
            }
            TokenKind::BlockComment {
                doc_style: None,
                terminated,
            } => {
                if terminated {
                    runs.block(lines.of(offset), lines.of(end - 1));
                } else {
                    runs.problems.push(format!(
                        "{}: a block comment that never ends",
                        lines.of(offset)
                    ));
                }
                adjacent = false;
            }
            TokenKind::Whitespace => {}
            _ => adjacent = false,
        }
        offset = end;
    }
    runs.finish()
}

/// A script comment: its byte range, and whether it is a line comment or a JSDoc block.
struct ScriptComment {
    start: usize,
    end: usize,
    line: bool,
    jsdoc: bool,
}

/// The comments of a TypeScript or JavaScript module, through oxc's parser (the one nsh bundles with).
fn script_comments(path: &Path, text: &str) -> Result<Vec<ScriptComment>, String> {
    let source_type = oxc_span::SourceType::from_path(path)
        .map_err(|e| format!("{}: {e}", path.display()))?
        .with_module(true);
    let allocator = oxc_allocator::Allocator::default();
    let parsed = oxc_parser::Parser::new(&allocator, text, source_type).parse();
    if let Some(error) = parsed.diagnostics.errors().next() {
        return Err(format!("parse {}: {error}", path.display()));
    }
    Ok(parsed
        .program
        .comments
        .iter()
        .map(|c| ScriptComment {
            start: c.span.start as usize,
            end: c.span.end as usize,
            line: c.is_line(),
            jsdoc: c.is_jsdoc(),
        })
        .collect())
}

/// TypeScript and JavaScript: JSDoc blocks are doc comments.
pub fn script(path: &Path, text: &str) -> Result<Vec<String>, String> {
    let lines = Lines::new(text);
    let mut runs = Runs::default();
    let mut previous_end: Option<usize> = None;
    for comment in script_comments(path, text)? {
        let (start, end) = (comment.start, comment.end);
        let adjacent = previous_end.is_some_and(|p| text[p..start].trim().is_empty());
        if comment.line {
            runs.line_comment(lines.of(start), adjacent);
        } else if !comment.jsdoc {
            runs.block(lines.of(start), lines.of(end - 1));
        } else {
            runs.close();
        }
        previous_end = Some(end);
    }
    Ok(runs.finish())
}

/// Whether a comment of the script `text` contains `word`; strings and code do not count.
pub fn mention(path: &Path, text: &str, word: &str) -> Result<bool, String> {
    Ok(script_comments(path, text)?
        .iter()
        .any(|c| text[c.start..c.end].contains(word)))
}

/// The comments `lexers` found in `text`, judged: line comments on consecutive lines with only whitespace between them form one comment.
pub fn judged(text: &str, spans: &[Span]) -> Vec<String> {
    let lines = Lines::new(text);
    let mut runs = Runs::default();
    let mut previous: Option<&Span> = None;
    for span in spans {
        let adjacent = previous
            .is_some_and(|p| p.kind == Kind::Line && text[p.end..span.start].trim().is_empty());
        match span.kind {
            Kind::Line => runs.line_comment(lines.of(span.start), adjacent),
            Kind::Block => runs.block(lines.of(span.start), lines.of(span.end - 1)),
            Kind::Doc => runs.close(),
            Kind::Open => {
                runs.close();
                runs.problems.push(format!(
                    "{}: a block comment that never ends",
                    lines.of(span.start)
                ));
            }
        }
        previous = Some(span);
    }
    runs.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SLASHES: &str = "//";

    #[test]
    fn rust_doc_comments_pass_and_plain_runs_fail() {
        let doc = format!("{SLASHES}/ One.\n{SLASHES}/ Two.\n{SLASHES} One line.\nfn a() {{}}\n");
        assert!(rust(&doc).is_empty());
        let run = format!("fn a() {{}}\n{SLASHES} one\n  {SLASHES} two\nfn b() {{}}\n");
        assert_eq!(rust(&run), ["2: a comment of 2 lines"]);
        let block = format!("fn a() {{}} /{} one\n two */\n", "*");
        assert_eq!(rust(&block), ["1: a block comment of 2 lines"]);
    }

    #[test]
    fn rust_comment_markers_inside_strings_are_text() {
        let text = format!("let a = \"\n{SLASHES} not a comment\n{SLASHES} still text\n\";\n");
        assert!(rust(&text).is_empty());
    }

    #[test]
    fn script_comments_follow_the_parser() {
        let path = Path::new("a.tsx");
        let jsdoc = "/** One.\n * Two.\n */\nexport const a = 1;\n";
        assert!(script(path, jsdoc).unwrap().is_empty());
        let template = format!("const a = `\n{SLASHES} text\n{SLASHES} text\n`;\n");
        assert!(script(path, &template).unwrap().is_empty());
        let trailing = format!("let a = 1; /{} one\n two */\n", "*");
        assert_eq!(
            script(path, &trailing).unwrap(),
            ["1: a block comment of 2 lines"]
        );
    }

    #[test]
    fn a_script_that_does_not_parse_is_an_error() {
        assert!(script(Path::new("a.ts"), "let = ;\n").is_err());
    }
}
