//! 1076 SavedViews: named filters kept for later: the saved views to switch between, each with its owner, and a name field to save what is on screen as another. (compose ffc44666)

use ely_nsh_base::{ButtonVariant, ListBoxVariant, SelectItem, Size, StackVariant, button, list_box, stack, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SavedViews`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SavedViewsProps {
    /// The saved views.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Who saved each.
    #[prop(default)]
    pub owners: Prop<Vec<SharedString>>,
    /// The view on show.
    #[prop(default)]
    pub current: Prop<u32>,
    /// An outlined or quiet list.
    #[prop(default)]
    pub variant: Prop<SavedViewsVariant>,
}

/// The looks of [`SavedViews`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SavedViewsVariant {
    /// An outlined list.
    #[default]
    Outline,
    /// A quiet list.
    Quiet,
}

/// What a [`SavedViews`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SavedViewsEvent {
    /// A view was chosen.
    #[args(view)]
    Open(u32),
    /// The screen was saved as a view.
    #[args(name)]
    Save(String),
}

/// named filters kept for later: the saved views to switch between, each with its owner, and a name field to save what is on screen as another.
#[component]
pub fn SavedViews(props: SavedViewsProps, cx: Scope<SavedViewsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let name = signal(String::new());
            stack().variant(StackVariant::Column)
                .child(
                    list_box().label(copy::SV_LABEL())
                        .items(Prop::bind(move || props.names.with(|n| props.owners.with(|o| n.iter().enumerate().map(|(i, x)| SelectItem::new(i.to_string(), SharedString::from(format!("{x} · {}", o.get(i).cloned().unwrap_or_default())))).collect::<Vec<_>>()))))
                        .value(Prop::bind(move || Some(SharedString::from(props.current.get().to_string()))))
                        .variant(Prop::bind(move || match props.variant.get() { SavedViewsVariant::Outline => ListBoxVariant::Outline, SavedViewsVariant::Quiet => ListBoxVariant::Quiet }))
                        .on_change(move |v: &String| { if let Ok(i) = v.parse() { cx.emit(SavedViewsEvent::Open(i)) } })
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            text_field().label(copy::SV_NAME()).placeholder(copy::SV_NAME_HINT()).size(Size::Small).on_change(move |v: &String| name.set(v.clone()))
                        )
                        .child(
                            button().label(copy::SV_SAVE()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(SavedViewsEvent::Save(name.get())))
                        )
                )
        })
    })
}
