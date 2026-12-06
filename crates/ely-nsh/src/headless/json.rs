//! JSON parsed with its keys in document order, for JsonViewer.

use std::fmt;

use serde::de::{Deserialize, Deserializer, MapAccess, Visitor};
use serde_json::value::RawValue;

/// A JSON value whose objects keep their keys in the order written.
#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    /// `null`, `true`, `false`, a number or a string, exactly as the source writes it.
    Scalar(String),
    /// An array's items.
    Array(Vec<Json>),
    /// An object's keys and values, in order.
    Object(Vec<(String, Json)>),
}

/// An object's members, in written order, each value still as source text.
struct Members<'a>(Vec<(String, &'a RawValue)>);

struct MembersVisitor;

impl<'de> Visitor<'de> for MembersVisitor {
    type Value = Members<'de>;

    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("a JSON object")
    }
    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Members<'de>, A::Error> {
        let mut entries = Vec::new();
        while let Some(entry) = map.next_entry::<String, &RawValue>()? {
            entries.push(entry);
        }
        Ok(Members(entries))
    }
}

impl<'de> Deserialize<'de> for Members<'de> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Members<'de>, D::Error> {
        d.deserialize_map(MembersVisitor)
    }
}

/// How deep arrays and objects may nest; deeper text is refused rather than recursed into.
pub const MAX_DEPTH: usize = 128;

/// The line and column (from 1) of byte `at` in `source`.
fn place(source: &str, at: usize) -> (usize, usize) {
    let before = &source[..at];
    let line = before.matches('\n').count() + 1;
    let column = before.rsplit('\n').next().map_or(0, |l| l.chars().count()) + 1;
    (line, column)
}

/// Where `fragment` (a slice of `source`) starts, in bytes.
fn offset(source: &str, fragment: &str) -> usize {
    fragment.as_ptr() as usize - source.as_ptr() as usize
}

/// The byte in `fragment` at serde's line and byte column (from 1), kept on a character boundary.
fn byte_at(fragment: &str, line: usize, column: usize) -> usize {
    let start: usize = fragment
        .split_inclusive('\n')
        .take(line.saturating_sub(1))
        .map(str::len)
        .sum();
    let mut at = (start + column.saturating_sub(1)).min(fragment.len());
    while !fragment.is_char_boundary(at) {
        at -= 1;
    }
    at
}

/// The tree under `raw`, a slice of `source`; scalars keep their exact text, errors point into `source`.
fn tree(source: &str, raw: &RawValue, depth: usize) -> Result<Json, (usize, usize)> {
    let text = raw.get();
    let at = offset(source, text);
    let nested = matches!(text.as_bytes().first(), Some(b'{' | b'['));
    if nested && depth >= MAX_DEPTH {
        return Err(place(source, at));
    }
    let inner = |e: serde_json::Error| place(source, at + byte_at(text, e.line(), e.column()));
    match text.as_bytes().first() {
        Some(b'{') => {
            let members: Members = serde_json::from_str(text).map_err(inner)?;
            let mut out: Vec<(String, Json)> = Vec::with_capacity(members.0.len());
            for (key, value) in members.0 {
                if out.iter().any(|(k, _)| *k == key) {
                    return Err(place(source, offset(source, value.get())));
                }
                out.push((key, tree(source, value, depth + 1)?));
            }
            Ok(Json::Object(out))
        }
        Some(b'[') => {
            let items: Vec<&RawValue> = serde_json::from_str(text).map_err(inner)?;
            items
                .into_iter()
                .map(|v| tree(source, v, depth + 1))
                .collect::<Result<_, _>>()
                .map(Json::Array)
        }
        _ => Ok(Json::Scalar(text.to_string())),
    }
}

/// The parsed text, or the line and column (from 1) where it stops being JSON this viewer shows: invalid text, a key written twice in one object, or nesting past [`MAX_DEPTH`].
pub fn parse(source: &str) -> Result<Json, (usize, usize)> {
    let raw = serde_json::from_str::<&RawValue>(source)
        .map_err(|e| place(source, byte_at(source, e.line(), e.column())))?;
    tree(source, raw, 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_keep_their_written_order_and_scalars_their_json_form() {
        let v = parse(r#"{"z": 1, "a": [true, null, "x\"y"], "m": 2.5}"#).unwrap();
        let Json::Object(entries) = v else {
            panic!("an object")
        };
        let keys: Vec<_> = entries.iter().map(|e| e.0.as_str()).collect();
        assert_eq!(keys, ["z", "a", "m"]);
        assert_eq!(
            entries[1].1,
            Json::Array(vec![
                Json::Scalar("true".into()),
                Json::Scalar("null".into()),
                Json::Scalar(r#""x\"y""#.into())
            ])
        );
    }

    #[test]
    fn scalars_keep_their_exact_source_text() {
        let v = parse(r#"[1.2300, 18446744073709551617, "A", 1e3]"#).unwrap();
        let texts = ["1.2300", "18446744073709551617", r#""A""#, "1e3"];
        assert_eq!(
            v,
            Json::Array(texts.iter().map(|t| Json::Scalar((*t).into())).collect())
        );
    }

    #[test]
    fn invalid_text_reports_where_it_breaks() {
        assert_eq!(parse("{\n  \"a\": ,\n}"), Err((2, 8)));
    }

    #[test]
    fn a_key_the_string_decoder_refuses_is_an_error_where_it_is() {
        assert_eq!(parse(r#"{"\ud800": 1}"#).map_err(|p| p.0), Err(1));
        let nested = "{\n  \"a\": {\"\\udc00x\": 1}\n}";
        let (line, _) = parse(nested).unwrap_err();
        assert_eq!(line, 2);
    }

    #[test]
    fn deep_nesting_is_refused_without_recursing() {
        let deep = "[".repeat(5000) + &"]".repeat(5000);
        assert!(parse(&deep).is_err());
        let fine = "[".repeat(MAX_DEPTH) + &"]".repeat(MAX_DEPTH);
        assert!(parse(&fine).is_ok());
    }

    #[test]
    fn a_key_written_twice_is_an_error_at_its_second_value() {
        assert_eq!(parse("{\"a\": 1,\n \"a\": 2}"), Err((2, 7)));
    }

    #[test]
    fn error_columns_count_characters_not_bytes() {
        assert_eq!(parse("{\"名\": }"), Err((1, 7)));
        assert_eq!(parse("{\"a\": {\"名\": }}"), Err((1, 13)));
        assert_eq!(parse("[\n  \"é\", ]"), Err((2, 8)));
    }
}
