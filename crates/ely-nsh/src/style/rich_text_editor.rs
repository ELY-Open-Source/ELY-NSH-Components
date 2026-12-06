//! RichTextEditor: NSH's rich editor over Markdown, with a row of uppercase format toggles.

use std::collections::BTreeMap;

use nsh_base::{
    rich_editor::{
        commands::registry::CommandRegistry,
        extensions::{markdown::markdown, starter},
        formats::{DocFormat, MarkdownFormat, MarkdownNames},
        model::Schema,
        state::{EditorState, EditorStateConfig},
        view::{EditorSession, NodeViews, RichEditorClasses, rich_editor},
    },
    theme,
};
use nsh_core::prelude::*;
use serde_json::{Value, json};

use super::{
    adapt::touch_height,
    form_field::named,
    tokens::{LINE, RADIUS, SPACE_SMALL, Size, focus_ring},
    typography::label,
};
use crate::{copy, headless::motion::QUICK_MS};

/// The props of [`RichTextEditor`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RichTextEditorProps {
    /// The name above it, uppercased; also what screen readers call it.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The text as Markdown; the app owns it and hears `onChange`.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Shown while it is empty.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// Small, default or large: its least height.
    #[prop(default)]
    pub size: Prop<Size>,
    /// Read only.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of a [`RichTextEditor`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RichTextEditorEvent {
    /// The whole text as Markdown after an edit.
    Change(SharedString),
}

/// The least height per step.
fn height(size: Size) -> f32 {
    match size {
        Size::Small => 96.0,
        Size::Default => 160.0,
        Size::Large => 320.0,
    }
}

/// One toolbar toggle: its writer name, the mark or node it checks, and the command it runs.
struct Format {
    name: &'static str,
    active: (&'static str, Option<Value>),
    command: (&'static str, Value),
}

fn formats() -> [Format; 5] {
    [
        Format {
            name: copy::RICH_BOLD,
            active: ("bold", None),
            command: ("toggleMark", json!({ "name": "bold" })),
        },
        Format {
            name: copy::RICH_ITALIC,
            active: ("italic", None),
            command: ("toggleMark", json!({ "name": "italic" })),
        },
        Format {
            name: copy::RICH_HEADING,
            active: ("heading", Some(json!({ "level": 2 }))),
            command: (
                "toggleNode",
                json!({ "name": "heading", "toggleName": "paragraph", "attrs": { "level": 2 } }),
            ),
        },
        Format {
            name: copy::RICH_LIST,
            active: ("bulletList", None),
            command: (
                "toggleList",
                json!({ "listName": "bulletList", "itemName": "listItem" }),
            ),
        },
        Format {
            name: copy::RICH_NUMBERED,
            active: ("orderedList", None),
            command: (
                "toggleList",
                json!({ "listName": "orderedList", "itemName": "listItem" }),
            ),
        },
    ]
}

/// A state of `schema` holding `markdown`, with the starter and Markdown-shortcut plugins.
pub(crate) fn state_of(schema: &Schema, text: &str) -> Result<EditorState, String> {
    let doc = MarkdownFormat::new(MarkdownNames::default())
        .parse(schema, text)
        .map_err(|e| format!("{e:?}"))?;
    let mut plugins = markdown(Default::default());
    plugins.extend(starter::plugins(schema));
    EditorState::create(
        EditorStateConfig::new(schema.clone())
            .doc(doc)
            .plugins(plugins),
    )
    .map_err(|e| format!("{e:?}"))
}

/// The session's document as Markdown.
pub(crate) fn markdown_of(session: &EditorSession) -> Result<String, String> {
    MarkdownFormat::new(MarkdownNames::default())
        .serialize(session.state().doc())
        .map_err(|e| format!("{e:?}"))
}

/// The library's ink: one accent for the caret, muted ground for the selection.
fn parts() -> RichEditorClasses {
    let mut c = RichEditorClasses::default();
    c.content = Some("text-foreground px-3 py-3".into());
    c.caret = Some("bg-primary".into());
    c.selection = Some("bg-muted".into());
    c.placeholder = Some("text-muted-foreground".into());
    c.list_marker = Some("text-muted-foreground".into());
    c.marks = Some(BTreeMap::from([("bold".into(), "font-bold".into())]));
    c
}

/// Text is Markdown both ways; NSH's starter keymap (Mod-B, Mod-I, Mod-Shift-7/8) also formats.
#[component]
pub fn RichTextEditor(
    props: RichTextEditorProps,
    cx: Scope<RichTextEditorEvent>,
) -> impl IntoElement {
    let spoken = named(props.label);
    let schema = Schema::new(starter::schema_spec()).expect("the starter schema is valid");
    let first = props.value.get_untracked();
    let failed = signal(None::<String>);
    let initial = state_of(&schema, &first).unwrap_or_else(|e| {
        log::error!(target: "ely_nsh::rich_text", "value is no Markdown this schema reads: {e}");
        failed.set(Some(e));
        state_of(&schema, "").expect("an empty document reads")
    });
    let session = EditorSession::new(initial, NodeViews::new());
    let last = signal(first);
    let tick = signal(0u32);
    {
        let (session, schema) = (session.clone(), schema.clone());
        effect(move || {
            let incoming = props.value.get();
            if incoming == last.get_untracked() {
                return;
            }
            match state_of(&schema, &incoming) {
                Ok(state) => {
                    session.update_state(state);
                    failed.set(None);
                }
                Err(e) => {
                    log::error!(target: "ely_nsh::rich_text", "value is no Markdown: {e}");
                    failed.set(Some(e));
                }
            }
            last.set(incoming);
        });
    }
    let changed = {
        let session = session.clone();
        move |_: &_| {
            tick.update(|n| *n += 1);
            match markdown_of(&session) {
                Ok(md) => {
                    let md = SharedString::from(md);
                    last.set(md.clone());
                    cx.emit(RichTextEditorEvent::Change(md));
                }
                Err(e) => log::error!(target: "ely_nsh::rich_text", "document as Markdown: {e}"),
            }
        }
    };
    let toggle = |f: Format| {
        let (session, schema) = (session.clone(), schema.clone());
        let check = session.clone();
        let (mark, attrs) = f.active;
        let attrs = attrs.and_then(|v| serde_json::from_value(v).ok());
        let on = computed(move || {
            tick.get();
            check.is_active(Some(mark), attrs.clone())
        });
        let (command, args) = f.command;
        nsh_base::toggle()
            .pressed(move || on.get())
            .disabled(props.disabled)
            .accessibility_label(f.name)
            .on_change(move |_: &bool| {
                match CommandRegistry::builtin().make(command, &args, &schema) {
                    Ok(c) => {
                        if !session.run(&c) {
                            log::info!(target: "ely_nsh::rich_text", "{command} does not apply here");
                        }
                        tick.update(|n| *n += 1);
                    }
                    Err(e) => log::error!(target: "ely_nsh::rich_text", "{command}: {e}"),
                }
            })
            .h(px(touch_height(28.0)))
            .px(px(8.0))
            .rounded(RADIUS)
            .items_center()
            .justify_center()
            .bg(move || if on.get() { theme().foreground } else { theme().background })
            .transition_colors()
            .duration(QUICK_MS)
            .hover(|s| s.bg(move || theme().muted))
            .focus(focus_ring)
            .child(
                label(f.name).text_color(move || {
                    if on.get() {
                        theme().background
                    } else {
                        theme().foreground
                    }
                }),
            )
    };
    let bar = nsh_base::toolbar()
        .flex_row()
        .flex_wrap()
        .gap(px(4.0))
        .accessibility_label(move || Some(format!("{}, {}", spoken(), copy::RICH_FORMATS).into()))
        .children(formats().into_iter().map(toggle).collect::<Vec<_>>());
    let surface = rich_editor()
        .editor(session)
        .editable(move || !props.disabled.get())
        .placeholder(move || Some(props.placeholder.get()))
        .classes(parts())
        .accessibility_label(move || Some(spoken()))
        .on_change(changed)
        .on_selection_change(move |_: &_| tick.update(|n| *n += 1))
        .w_full()
        .min_h(move || px(height(props.size.get())))
        .rounded(RADIUS)
        .border(LINE)
        .border_color(move || theme().input)
        .focus_within(focus_ring);
    view()
        .flex_col()
        .gap(SPACE_SMALL)
        .w_full()
        .child(label(props.label))
        .child(bar)
        .child(surface)
        .child(when(
            move || failed.get().is_some(),
            move || label(copy::RICH_INVALID).text_color(move || theme().foreground),
        ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markdown_reads_and_writes_back() {
        let schema = Schema::new(starter::schema_spec()).unwrap();
        let state = state_of(
            &schema,
            "## Mix\n\n**Loud** and *wide*\n\n- Kick\n- Snare\n",
        )
        .unwrap();
        let session = EditorSession::new(state, NodeViews::new());
        let md = markdown_of(&session).unwrap();
        assert!(md.contains("## Mix"), "{md}");
        assert!(md.contains("**Loud**"), "{md}");
        assert!(md.contains("Kick"), "{md}");
    }
}
