//! In-repository targets of a Markdown file's links, images and link reference definitions, read by a CommonMark parser, and of its HTML's `src` and `href`.

use pulldown_cmark::{Event, LinkType, Parser, Tag, TagEnd};
use std::path::{Component, Path, PathBuf};

/// Why each in-repository target of the Markdown `text` of `file` is missing, with its line; inline links first, then every reference definition, used or not.
pub fn missing(root: &Path, file: &Path, text: &str) -> Result<Vec<String>, String> {
    let line_of = |offset: usize| text[..offset].matches('\n').count() + 1;
    let parser = Parser::new(text);
    let mut targets: Vec<(usize, String)> = Vec::new();
    let mut definitions: Vec<(usize, String)> = parser
        .reference_definitions()
        .iter()
        .map(|(_, def)| (def.span.start, def.dest.to_string()))
        .collect();
    let mut block: Option<(usize, String)> = None;
    for (event, range) in parser.into_offset_iter() {
        match event {
            Event::Start(Tag::HtmlBlock) => block = Some((range.start, String::new())),
            Event::End(TagEnd::HtmlBlock) => {
                let (start, html) = block.take().ok_or("an HTML block that never started")?;
                targets.extend(html_targets(&html).into_iter().map(|t| (start, t)));
            }
            Event::Start(
                Tag::Link {
                    link_type,
                    dest_url,
                    ..
                }
                | Tag::Image {
                    link_type,
                    dest_url,
                    ..
                },
            ) if !from_definition(link_type) => targets.push((range.start, dest_url.to_string())),
            Event::Html(html) | Event::InlineHtml(html) => match block.as_mut() {
                Some((_, whole)) => whole.push_str(&html),
                None => targets.extend(html_targets(&html).into_iter().map(|t| (range.start, t))),
            },
            _ => {}
        }
    }
    definitions.sort();
    let mut problems = Vec::new();
    for (offset, target) in targets.into_iter().chain(definitions) {
        if let Some(problem) = absent(root, file, &target)? {
            problems.push(format!("{}: {problem}", line_of(offset)));
        }
    }
    Ok(problems)
}

/// Links whose destination comes from a reference definition, which is checked itself.
fn from_definition(link_type: LinkType) -> bool {
    matches!(
        link_type,
        LinkType::Reference | LinkType::Collapsed | LinkType::Shortcut
    )
}

/// The paths the tags in `html` load or link: `src`, `href`, `poster`, and each candidate of `srcset`.
fn html_targets(html: &str) -> Vec<String> {
    let mut found = Vec::new();
    for token in html5gum::Tokenizer::new(html) {
        let Ok(token) = token;
        if let html5gum::Token::StartTag(tag) = token {
            for (name, value) in &tag.attributes {
                let value = String::from_utf8_lossy(value.as_slice());
                match name.as_slice() {
                    b"src" | b"href" | b"poster" => found.push(value.into_owned()),
                    b"srcset" => found.extend(srcset_urls(&value)),
                    _ => {}
                }
            }
        }
    }
    found
}

/// The candidate URLs of a `srcset`, by the WHATWG algorithm: a URL runs to the next whitespace less its trailing commas, and its descriptors run to a comma outside parentheses.
fn srcset_urls(value: &str) -> Vec<String> {
    let ascii_space = |c: char| matches!(c, ' ' | '\t' | '\n' | '\x0C' | '\r');
    let mut urls = Vec::new();
    let mut rest = value;
    loop {
        rest = rest.trim_start_matches(|c| ascii_space(c) || c == ',');
        if rest.is_empty() {
            return urls;
        }
        let end = rest.find(ascii_space).unwrap_or(rest.len());
        let url = &rest[..end];
        rest = &rest[end..];
        let trimmed = url.trim_end_matches(',');
        urls.push(trimmed.to_string());
        if trimmed.len() < url.len() {
            continue;
        }
        let mut depth = 0usize;
        let mut cut = rest.len();
        for (i, c) in rest.char_indices() {
            match c {
                '(' => depth += 1,
                ')' => depth = depth.saturating_sub(1),
                ',' if depth == 0 => {
                    cut = i + 1;
                    break;
                }
                _ => {}
            }
        }
        rest = &rest[cut..];
    }
}

/// `text` with `%XX` escapes decoded; `None` when an escape is malformed or the bytes are not UTF-8.
fn percent_decoded(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = std::str::from_utf8(bytes.get(i + 1..i + 3)?).ok()?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// Why `target`, linked from `file`, is not a file or directory of the repository; `None` when it is or is external.
fn absent(root: &Path, file: &Path, target: &str) -> Result<Option<String>, String> {
    if target.is_empty()
        || target.starts_with('#')
        || target.contains("://")
        || target.starts_with("mailto:")
    {
        return Ok(None);
    }
    let raw = target.split(['#', '?']).next().unwrap_or_default();
    let Some(path) = percent_decoded(raw) else {
        return Ok(Some(format!("{target} is not valid percent-encoding")));
    };
    let joined = match path.strip_prefix('/') {
        Some(from_root) => root.join(from_root),
        None => file.parent().unwrap_or(root).join(&path),
    };
    let resolved = normal(&joined);
    if !resolved.starts_with(normal(root)) {
        return Ok(Some(format!("{target} leaves the repository")));
    }
    let exists = resolved
        .try_exists()
        .map_err(|e| format!("look up {}: {e}", resolved.display()))?;
    Ok((!exists).then(|| format!("{target} does not exist")))
}

/// `path` with `.` and `..` resolved by name.
fn normal(path: &Path) -> PathBuf {
    let mut resolved = PathBuf::new();
    for part in path.components() {
        match part {
            Component::ParentDir => {
                resolved.pop();
            }
            Component::CurDir => {}
            other => resolved.push(other),
        }
    }
    resolved
}

#[cfg(test)]
mod tests {
    use super::*;

    fn problems(text: &str) -> Vec<String> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        missing(root, &root.join("README.md"), text).unwrap()
    }

    #[test]
    fn r01_4_srcset_candidates_are_split_as_whatwg_parses_them() {
        assert_eq!(
            srcset_urls("Cargo.toml?v=1,2 1x, src/main.rs 2x"),
            ["Cargo.toml?v=1,2", "src/main.rs"]
        );
        assert_eq!(
            srcset_urls(" ,Cargo.toml, src/main.rs,,  gone.png "),
            ["Cargo.toml", "src/main.rs", "gone.png"]
        );
        assert_eq!(
            srcset_urls("a.png 1x (b, c), d.png\t2x,e.png"),
            ["a.png", "d.png", "e.png"]
        );
        assert_eq!(srcset_urls("a.png,b.png 2x"), ["a.png,b.png"]);
        assert!(srcset_urls(" , ").is_empty());
        assert!(problems("<img srcset=\"Cargo.toml?v=1,2 1x, src/main.rs 2x\">\n").is_empty());
        assert_eq!(
            problems("<img srcset=\"Cargo.toml?v=1,2 1x, gone.png?v=3,4 2x\">\n"),
            ["1: gone.png?v=3,4 does not exist"]
        );
    }

    #[test]
    fn html_attributes_are_read_in_any_quoting() {
        assert_eq!(
            html_targets("<img src='a.png'> <a href=b.md>x</a> <img src=\"c.png\" alt=x>"),
            ["a.png", "b.md", "c.png"]
        );
    }

    #[test]
    fn reference_definitions_and_angle_brackets_are_destinations() {
        assert_eq!(
            problems("[a][x] [b](<no such.md>)\n\n[x]: gone.md\n"),
            ["1: no such.md does not exist", "3: gone.md does not exist"]
        );
    }

    #[test]
    fn review2_8_an_unreferenced_definition_is_checked_too() {
        assert_eq!(
            problems("Text.\n\n[说明]: missing.md\n"),
            ["3: missing.md does not exist"]
        );
        assert_eq!(
            problems("![shot][s] [again][s]\n\n[s]: none/none.png \"Title\"\n"),
            ["3: none/none.png does not exist"]
        );
        assert!(problems("[a]\n\n[a]: Cargo.toml#deps\n[b]: <src/main.rs>\n").is_empty());
    }

    #[test]
    fn every_kind_of_destination_is_checked_and_valid_ones_pass() {
        let valid = "[a](Cargo.toml \"t\") [b](src/main.rs?x#y) [c](./src/../Cargo.toml) [d](%73rc/main.rs)\n";
        assert!(problems(valid).is_empty());
        let external = "[e](https://nsh.dev/x.md) [f](mailto:a@b.c) [g](#top) <https://nsh.dev>\n";
        assert!(problems(external).is_empty());
        assert_eq!(
            problems("[d](no%20such.md)\n"),
            ["1: no%20such.md does not exist"]
        );
        assert_eq!(
            problems("[d](bad%zz.md)\n"),
            ["1: bad%zz.md is not valid percent-encoding"]
        );
        assert_eq!(
            problems("<p>\n<img\n  src=\"gone.png\">\n<a href='gone.md'>x</a>\n</p>\n"),
            ["1: gone.png does not exist", "1: gone.md does not exist"]
        );
        assert_eq!(
            problems("Inline <img src=gone.png> here.\n"),
            ["1: gone.png does not exist"]
        );
        assert_eq!(
            problems(
                "<picture><source srcset=\"Cargo.toml 1x, gone@2x.png 2x\"><video poster=gone.jpg></video></picture>\n"
            ),
            [
                "1: gone@2x.png does not exist",
                "1: gone.jpg does not exist"
            ]
        );
        assert_eq!(
            problems("[up](/../x.md)\n"),
            ["1: /../x.md leaves the repository"]
        );
    }
}
