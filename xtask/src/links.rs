//! In-repository targets of a Markdown file's links and images, read by a CommonMark parser, and of its HTML's `src` and `href`.

use pulldown_cmark::{Event, Parser, Tag};
use std::path::{Component, Path, PathBuf};

/// Why each in-repository target of the Markdown `text` of `file` is missing, with its line.
pub fn missing(root: &Path, file: &Path, text: &str) -> Vec<String> {
    let mut problems = Vec::new();
    let line_of = |offset: usize| text[..offset].matches('\n').count() + 1;
    for (event, range) in Parser::new(text).into_offset_iter() {
        let targets = match event {
            Event::Start(Tag::Link { dest_url, .. } | Tag::Image { dest_url, .. }) => {
                vec![dest_url.to_string()]
            }
            Event::Html(html) | Event::InlineHtml(html) => html_targets(&html),
            _ => continue,
        };
        for target in targets {
            if let Some(problem) = absent(root, file, &target) {
                problems.push(format!("{}: {problem}", line_of(range.start)));
            }
        }
    }
    problems
}

/// The `src` and `href` values of the tags in `html`.
fn html_targets(html: &str) -> Vec<String> {
    let mut found = Vec::new();
    for token in html5gum::Tokenizer::new(html) {
        let Ok(token) = token;
        if let html5gum::Token::StartTag(tag) = token {
            for (name, value) in &tag.attributes {
                if name.as_slice() == b"src" || name.as_slice() == b"href" {
                    found.push(String::from_utf8_lossy(value.as_slice()).into_owned());
                }
            }
        }
    }
    found
}

/// Why `target`, linked from `file`, is not a file or directory of the repository; `None` when it is or is external.
fn absent(root: &Path, file: &Path, target: &str) -> Option<String> {
    if target.is_empty()
        || target.starts_with('#')
        || target.contains("://")
        || target.starts_with("mailto:")
    {
        return None;
    }
    let path = target
        .split(['#', '?'])
        .next()
        .unwrap_or("")
        .replace("%20", " ");
    let joined = match path.strip_prefix('/') {
        Some(from_root) => root.join(from_root),
        None => file.parent().unwrap_or(root).join(&path),
    };
    let resolved = normal(&joined);
    if !resolved.starts_with(normal(root)) {
        return Some(format!("{target} leaves the repository"));
    }
    (!resolved.exists()).then(|| format!("{target} does not exist"))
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

    #[test]
    fn html_attributes_are_read_in_any_quoting() {
        assert_eq!(
            html_targets("<img src='a.png'> <a href=b.md>x</a> <img src=\"c.png\" alt=x>"),
            ["a.png", "b.md", "c.png"]
        );
    }

    #[test]
    fn reference_definitions_and_angle_brackets_are_destinations() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let file = root.join("README.md");
        let text = "[a][x] [b](<no such.md>)\n\n[x]: gone.md\n";
        assert_eq!(
            missing(root, &file, text),
            ["1: gone.md does not exist", "1: no such.md does not exist"]
        );
    }
}
