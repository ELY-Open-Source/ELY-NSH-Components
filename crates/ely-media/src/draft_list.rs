//! 2020 DraftList: unfinished uploads: a table of drafts with their state and last edit, a press opening one, and a new-draft key. (compose 91068e5b)

use ely_nsh_base::{BadgeVariant, ButtonVariant, DataTableVariant, HeadingVariant, Size, StackVariant, badge, button, data_table, heading, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DraftList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DraftListProps {
    /// The drafts.
    #[prop(default)]
    pub titles: Prop<Vec<SharedString>>,
    /// Each draft's state.
    #[prop(default)]
    pub states: Prop<Vec<SharedString>>,
    /// When each was last edited.
    #[prop(default)]
    pub edited: Prop<Vec<SharedString>>,
    /// Outline, striped or ledger rows.
    #[prop(default)]
    pub variant: Prop<DraftListVariant>,
}

/// The looks of [`DraftList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DraftListVariant {
    /// Outline.
    #[default]
    Outline,
    /// Striped.
    Striped,
    /// A ledger.
    Ledger,
}

/// What a [`DraftList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DraftListEvent {
    /// A draft was opened.
    #[args(draft)]
    Open(u32),
    /// A new draft was asked for.
    New,
}

/// unfinished uploads: a table of drafts with their state and last edit, a press opening one, and a new-draft key.
#[component]
pub fn DraftList(props: DraftListProps, cx: Scope<DraftListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(copy::DL_TITLE()).variant(HeadingVariant::Section)
                        )
                        .child(
                            badge().label(Prop::bind(move || SharedString::from(props.titles.with(|t| t.len()).to_string()))).variant(BadgeVariant::Outline).size(Size::Small)
                        )
                        .child(
                            button().label(copy::DL_NEW()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(DraftListEvent::New))
                        )
                )
                .child(
                    data_table().label(copy::DL_TITLE()).columns(split(copy::DL_COLUMNS())).empty(copy::DL_EMPTY()).sort(copy::DL_SORT()).size(Size::Small)
                        .rows(Prop::bind(move || props.titles.with(|t| t.iter().enumerate().map(|(i, n)| vec![n.clone(), props.states.with(|s| s.get(i).cloned().unwrap_or_default()), props.edited.with(|e| e.get(i).cloned().unwrap_or_default())]).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { DraftListVariant::Outline => DataTableVariant::Outline, DraftListVariant::Striped => DataTableVariant::Striped, DraftListVariant::Ledger => DataTableVariant::Ledger }))
                        .on_select(move |i: &u32| cx.emit(DraftListEvent::Open(*i)))
                )
        })
    })
}
