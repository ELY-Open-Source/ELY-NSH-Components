//! 1148 CannedResponses: saved replies an agent drops into a ticket: the replies by folder, a search, the chosen reply's text, and a key to insert it. (compose 3f0af7ff)

use ely_nsh_base::{CardVariant, ListBoxVariant, SelectItem, Size, StackVariant, card, list_box, search_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CannedResponses`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CannedResponsesProps {
    /// The folders.
    #[prop(default)]
    pub folders: Prop<Vec<SharedString>>,
    /// The replies.
    #[prop(default)]
    pub titles: Prop<Vec<SharedString>>,
    /// Each reply's folder.
    #[prop(default)]
    pub members: Prop<Vec<u32>>,
    /// Each reply's text.
    #[prop(default)]
    pub bodies: Prop<Vec<SharedString>>,
    /// An outlined or quiet list.
    #[prop(default)]
    pub variant: Prop<CannedResponsesVariant>,
}

/// The looks of [`CannedResponses`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CannedResponsesVariant {
    /// Outlined.
    #[default]
    Outline,
    /// Quiet.
    Quiet,
}

/// What a [`CannedResponses`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CannedResponsesEvent {
    /// A reply was inserted.
    #[args(reply)]
    Insert(u32),
}

/// saved replies an agent drops into a ticket: the replies by folder, a search, the chosen reply's text, and a key to insert it.
#[component]
pub fn CannedResponses(props: CannedResponsesProps, cx: Scope<CannedResponsesEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let query = signal(String::new());
            let chosen = signal(None::<SharedString>);
            let at = move || chosen.get().and_then(|v| v.parse::<usize>().ok());
            let items = move || props.titles.with(|t| props.members.with(|m| props.folders.with(|f| t.iter().enumerate().filter(|(_, x)| x.to_lowercase().contains(&query.get().to_lowercase()))
                .map(|(i, x)| SelectItem::new(i.to_string(), SharedString::from(format!("{} · {}", f.get(m.get(i).copied().unwrap_or(0) as usize).cloned().unwrap_or_default(), x)))).collect::<Vec<_>>())));
            stack().variant(StackVariant::Row)
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            search_field().label(copy::CR_FIND()).placeholder(copy::CR_FIND_HINT()).clear(copy::CR_CLEAR()).size(Size::Small).on_change(move |v: &String| query.set(v.clone()))
                        )
                        .child(
                            list_box().label(copy::CR_LABEL()).items(Prop::bind(items)).value(Prop::bind(move || chosen.get())).size(Size::Small)
                                .variant(Prop::bind(move || match props.variant.get() { CannedResponsesVariant::Outline => ListBoxVariant::Outline, CannedResponsesVariant::Quiet => ListBoxVariant::Quiet }))
                                .on_change(move |v: &String| chosen.set(Some(v.clone().into())))
                        )
                )
                .child(
                    card().title(Prop::bind(move || at().and_then(|i| props.titles.with(|t| t.get(i).cloned())).unwrap_or_else(|| SharedString::from(copy::CR_PICK()))))
                        .body(Prop::bind(move || at().and_then(|i| props.bodies.with(|b| b.get(i).cloned())).unwrap_or_default())).action(copy::CR_INSERT()).variant(CardVariant::Outline)
                        .on_action(move || { if let Some(i) = at() { cx.emit(CannedResponsesEvent::Insert(i as u32)) } })
                )
        })
    })
}
