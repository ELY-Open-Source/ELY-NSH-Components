//! 1272 KeybindingEditor: an editor's key bindings: a find field over commands, the bindings as a table of command, keys and when, the chosen binding's keys as caps, a field for new keys, and a save key. (compose 82517136)

use ely_nsh_base::{ButtonVariant, DataTableVariant, KbdVariant, Size, StackVariant, button, data_table, kbd, search_field, stack, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`KeybindingEditor`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct KeybindingEditorProps {
    /// The commands.
    #[prop(default)]
    pub commands: Prop<Vec<SharedString>>,
    /// Each command's keys, joined by +.
    #[prop(default)]
    pub keys: Prop<Vec<SharedString>>,
    /// When each binding applies.
    #[prop(default)]
    pub contexts: Prop<Vec<SharedString>>,
    /// Outline, striped or ledger.
    #[prop(default)]
    pub variant: Prop<KeybindingEditorVariant>,
}

/// The looks of [`KeybindingEditor`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum KeybindingEditorVariant {
    /// Outlined.
    #[default]
    Outline,
    /// Striped.
    Striped,
    /// A ledger.
    Ledger,
}

/// What a [`KeybindingEditor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum KeybindingEditorEvent {
    /// A command was given new keys.
    #[args(command, keys)]
    Bind(u32, String),
}

/// an editor's key bindings: a find field over commands, the bindings as a table of command, keys and when, the chosen binding's keys as caps, a field for new keys, and a save key.
#[component]
pub fn KeybindingEditor(props: KeybindingEditorProps, cx: Scope<KeybindingEditorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let query = signal(String::new());
            let at = signal(None::<usize>);
            let next = signal(String::new());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let keep = move || props.commands.with(|c| (0..c.len()).filter(|i| query.with(|q| c[*i].to_lowercase().contains(&q.to_lowercase()))).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::KB_FIND()).placeholder(copy::KB_FIND_HINT()).clear(copy::KB_CLEAR()).size(Size::Small).on_change(move |v: &String| { query.set(v.clone()); at.set(None) })
                )
                .child(
                    data_table().label(copy::KB_LABEL()).columns(split(copy::KB_COLUMNS())).empty(copy::KB_EMPTY()).sort(copy::KB_SORT()).size(Size::Small)
                        .rows(Prop::bind(move || props.commands.with(|c| props.keys.with(|k| props.contexts.with(|w| keep().into_iter().map(|i| vec![c[i].clone(), k.get(i).cloned().unwrap_or_default(), w.get(i).cloned().unwrap_or_default()]).collect::<Vec<_>>())))))
                        .variant(Prop::bind(move || match props.variant.get() { KeybindingEditorVariant::Outline => DataTableVariant::Outline, KeybindingEditorVariant::Striped => DataTableVariant::Striped, KeybindingEditorVariant::Ledger => DataTableVariant::Ledger }))
                        .on_select(move |i: &u32| at.set(keep().get(*i as usize).copied()))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            kbd().variant(KbdVariant::Outline).size(Size::Small)
                                .keys(Prop::bind(move || props.keys.with(|k| at.get().and_then(|i| k.get(i)).map(|x| x.split('+').map(|p| SharedString::from(p.to_string())).collect::<Vec<_>>()).unwrap_or_default())))
                                .action(Prop::bind(move || props.commands.with(|c| at.get().and_then(|i| c.get(i).cloned()).unwrap_or(SharedString::from(copy::KB_PICK())))))
                        )
                        .child(
                            text_field().label(copy::KB_NEW()).placeholder(copy::KB_NEW_HINT()).size(Size::Small).on_change(move |v: &String| next.set(v.clone()))
                        )
                        .child(
                            button().label(copy::KB_SAVE()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || { if let Some(i) = at.get() { cx.emit(KeybindingEditorEvent::Bind(i as u32, next.get())) } })
                        )
                )
        })
    })
}
