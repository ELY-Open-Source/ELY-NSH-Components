//! 1165 BranchSelector: the branch or tag in view: a key naming it that opens a pane with a switch between branches and tags, a find box over them, and a key to create a branch from what was typed. (compose 82517136)

use ely_nsh_base::{ButtonVariant, PopoverVariant, SelectItem, Size, button, combobox, popover, segmented_control};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BranchSelector`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BranchSelectorProps {
    /// The branches.
    #[prop(default)]
    pub branches: Prop<Vec<SharedString>>,
    /// The tags.
    #[prop(default)]
    pub tags: Prop<Vec<SharedString>>,
    /// The branch or tag in view.
    #[prop(default)]
    pub current: Prop<SharedString>,
    /// A card or ink pane.
    #[prop(default)]
    pub variant: Prop<BranchSelectorVariant>,
}

/// The looks of [`BranchSelector`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BranchSelectorVariant {
    /// A card.
    #[default]
    Card,
    /// Ink.
    Ink,
}

/// What a [`BranchSelector`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BranchSelectorEvent {
    /// Another branch or tag was chosen.
    #[args(name)]
    Switch(String),
    /// A new branch was asked for.
    #[args(name)]
    Create(String),
}

/// the branch or tag in view: a key naming it that opens a pane with a switch between branches and tags, a find box over them, and a key to create a branch from what was typed.
#[component]
pub fn BranchSelector(props: BranchSelectorProps, cx: Scope<BranchSelectorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let kind = signal(0u32);
            let query = signal(String::new());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let names = move || if kind.get() == 0 { props.branches.get() } else { props.tags.get() };
            popover().trigger(props.current).title(copy::BS_TITLE()).close(copy::BS_CLOSE())
                .variant(Prop::bind(move || match props.variant.get() { BranchSelectorVariant::Card => PopoverVariant::Card, BranchSelectorVariant::Ink => PopoverVariant::Ink }))
                .child(
                    segmented_control().label(copy::BS_KIND()).items(split(copy::BS_KINDS())).value(Prop::bind(move || kind.get())).size(Size::Small).on_change(move |i: &u32| kind.set(*i))
                )
                .child(
                    combobox().label(copy::BS_FIND()).placeholder(copy::BS_FIND_HINT()).empty(copy::BS_NONE()).size(Size::Small)
                        .items(Prop::bind(move || names().into_iter().map(|n| SelectItem::new(n.clone(), n)).collect::<Vec<_>>()))
                        .value(Prop::bind(move || Some(props.current.get())))
                        .on_change(move |v: &String| cx.emit(BranchSelectorEvent::Switch(v.clone())))
                        .on_query(move |q: &String| query.set(q.clone()))
                )
                .child(
                    button().variant(ButtonVariant::Outline).size(Size::Small)
                        .label(Prop::bind(move || SharedString::from(copy::BS_CREATE().replace("{name}", &query.get()))))
                        .disabled(Prop::bind(move || kind.get() == 1 || query.with(|q| q.trim().is_empty())))
                        .on_press(move || cx.emit(BranchSelectorEvent::Create(query.get())))
                )
        })
    })
}
