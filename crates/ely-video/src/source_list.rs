//! 1486 SourceList: the sources in the scene with their kind, ticked while they show, and keys to add or remove one. (compose dd463052)

use ely_nsh_base::{CheckboxGroupVariant, Size, StackVariant, button_group, checkbox_group, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SourceList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SourceListProps {
    /// The sources, top first.
    #[prop(default)]
    pub sources: Prop<Vec<SharedString>>,
    /// A line under each, its kind.
    #[prop(default)]
    pub kinds: Prop<Vec<SharedString>>,
    /// The sources showing.
    #[prop(default)]
    pub shown: Prop<Vec<SharedString>>,
    /// A list or cards.
    #[prop(default)]
    pub variant: Prop<SourceListVariant>,
}

/// The looks of [`SourceList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SourceListVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`SourceList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SourceListEvent {
    /// The sources showing changed.
    #[args(sources)]
    Show(Vec<String>),
    /// A key was pressed: 0 add, 1 remove.
    #[args(action)]
    Edit(u32),
}

/// the sources in the scene with their kind, ticked while they show, and keys to add or remove one.
#[component]
pub fn SourceList(props: SourceListProps, cx: Scope<SourceListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    checkbox_group().label(copy::SO_LIST()).items(props.sources).hints(props.kinds).value(props.shown).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { SourceListVariant::List => CheckboxGroupVariant::List, SourceListVariant::Card => CheckboxGroupVariant::Card }))
                        .on_change(move |v: &Vec<String>| cx.emit(SourceListEvent::Show(v.clone())))
                )
                .child(
                    button_group().label(copy::SO_ACTIONS()).items(split(copy::SO_KEYS())).size(Size::Small).on_press(move |k: &u32| cx.emit(SourceListEvent::Edit(*k)))
                )
        })
    })
}
