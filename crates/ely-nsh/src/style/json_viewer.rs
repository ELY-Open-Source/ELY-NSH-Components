//! JsonViewer: JSON as a monospace outline in written key order; objects and arrays open and close, collapsed ones show their count.

use nsh_base::TreeItem;
use nsh_core::prelude::*;

use super::{
    tokens::Size,
    tree::{TreeVariant, tree},
    typography::body,
};
use crate::{
    copy,
    headless::json::{Json, parse},
};

/// The props of [`JsonViewer`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct JsonViewerProps {
    /// The name above it, uppercased; also what screen readers call the outline.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The JSON text.
    #[prop(default)]
    pub source: Prop<SharedString>,
    /// Small, default or large rows.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The events of a [`JsonViewer`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum JsonViewerEvent {
    /// Another value was selected: its JSON pointer (`/tracks/0/name`).
    Select(SharedString),
}

/// What a row shows after its key: a scalar as JSON writes it, a container as its count.
fn summary(value: &Json) -> String {
    match value {
        Json::Scalar(s) => s.clone(),
        Json::Array(items) => copy::JSON_ITEMS.replace("{n}", &items.len().to_string()),
        Json::Object(entries) => copy::JSON_KEYS.replace("{n}", &entries.len().to_string()),
    }
}

/// A JSON pointer token: `~` and `/` escaped.
fn token(key: &str) -> String {
    key.replace('~', "~0").replace('/', "~1")
}

/// The outline rows under `value`, whose pointer is `path`.
fn items(value: &Json, path: &str) -> Vec<TreeItem> {
    let entry = |key: String, child: &Json| {
        let id = format!("{path}/{}", token(&key));
        let mut item = TreeItem::default();
        item.label = format!("{key}: {}", summary(child)).into();
        item.children = items(child, &id);
        item.id = id.into();
        item
    };
    match value {
        Json::Scalar(_) => Vec::new(),
        Json::Array(list) => list
            .iter()
            .enumerate()
            .map(|(i, v)| entry(i.to_string(), v))
            .collect(),
        Json::Object(entries) => entries.iter().map(|(k, v)| entry(k.clone(), v)).collect(),
    }
}

/// The outline, or where the text stops being JSON.
fn outline(source: &str) -> Result<Vec<TreeItem>, String> {
    match parse(source) {
        Ok(Json::Scalar(s)) => {
            let mut item = TreeItem::default();
            item.id = ROOT.into();
            item.label = s.into();
            Ok(vec![item])
        }
        Ok(value) => Ok(items(&value, "")),
        Err((line, column)) => Err(copy::JSON_INVALID
            .replace("{line}", &line.to_string())
            .replace("{column}", &column.to_string())),
    }
}

/// No row: JSON pointers are empty or start with `/`.
const UNSELECTED: &str = "#";

/// A scalar root's row; Tree reserves the empty id for no selection, so it is reported as the empty pointer.
const ROOT: &str = "$";

/// The library's Tree in its mono look; the first level opens at first, and a new source is a new document: its expansion and selection start over.
#[component]
pub fn JsonViewer(props: JsonViewerProps, cx: Scope<JsonViewerEvent>) -> impl IntoElement {
    let parsed = computed(move || {
        let out = outline(&props.source.get());
        if let Err(e) = &out {
            log::error!("JsonViewer: {e}");
        }
        out
    });
    let selected = signal(SharedString::from(UNSELECTED));
    effect(move || {
        props.source.with(|_| ());
        selected.set(SharedString::from(UNSELECTED));
    });
    let rows = move || parsed.with(|p| p.clone().unwrap_or_default());
    let open = move || rows().iter().map(|i| i.id.clone()).collect::<Vec<_>>();
    let outline_view = move || {
        tree()
            .label(props.label)
            .items(rows)
            .default_expanded(open)
            .value(move || selected.get())
            .variant(TreeVariant::Mono)
            .size(props.size)
            .on_change(move |id: &SharedString| {
                selected.set(id.clone());
                let pointer = if id.as_str() == ROOT {
                    SharedString::default()
                } else {
                    id.clone()
                };
                cx.emit(JsonViewerEvent::Select(pointer));
            })
    };
    view()
        .flex_col()
        .flex_1()
        .min_h(px(0.0))
        .child(when(
            move || parsed.with(|p| p.is_ok()),
            move || {
                dynamic(move || {
                    props.source.with(|_| ());
                    untracked(outline_view)
                })
            },
        ))
        .child(when(
            move || parsed.with(|p| p.is_err()),
            move || {
                body(move || {
                    SharedString::from(parsed.with(|p| p.clone().err().unwrap_or_default()))
                })
                .role(AccessibilityRole::Text)
            },
        ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_carry_pointers_and_containers_their_counts() {
        let rows = outline(r#"{"a/b": [1, {"c": null}], "d": "x"}"#).unwrap();
        assert_eq!(rows[0].id, "/a~1b");
        assert_eq!(
            rows[0].label.as_str(),
            format!("a/b: {}", copy::JSON_ITEMS.replace("{n}", "2"))
        );
        assert_eq!(rows[0].children[1].children[0].id, "/a~1b/1/c");
        assert_eq!(rows[0].children[1].children[0].label, "c: null");
        assert_eq!(rows[1].label, r#"d: "x""#);
    }

    #[test]
    fn broken_text_says_where() {
        let e = outline("[1,").unwrap_err();
        assert!(e.contains('1'), "{e}");
    }
}
