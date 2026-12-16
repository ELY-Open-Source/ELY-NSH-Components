//! 0492 SubAccountList: an account and the pockets under it as an outline with balances; a pocket is opened by its row, a new one added below. (compose e926d1c2)

use ely_nsh_base::{ButtonVariant, StackVariant, TreeTableVariant, button, stack, tree_table};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SubAccountList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SubAccountListProps {
    /// Name and balance per row, in outline order.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Each row's depth: 0 an account, 1 a pocket.
    #[prop(default)]
    pub depths: Prop<Vec<u32>>,
    /// Ruled or outlined table.
    #[prop(default)]
    pub variant: Prop<SubAccountListVariant>,
}

/// The looks of [`SubAccountList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SubAccountListVariant {
    /// A ruled table.
    #[default]
    Table,
    /// An outlined table.
    Outline,
}

/// What a [`SubAccountList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SubAccountListEvent {
    /// A row was opened.
    #[args(index)]
    Select(u32),
    /// A new pocket was asked for.
    Add,
}

/// an account and the pockets under it as an outline with balances; a pocket is opened by its row, a new one added below.
#[component]
pub fn SubAccountList(props: SubAccountListProps, cx: Scope<SubAccountListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    tree_table().label(copy::SA_LABEL()).columns(split(copy::SA_COLUMNS())).rows(props.rows).depths(props.depths)
                        .variant(Prop::bind(move || match props.variant.get() { SubAccountListVariant::Table => TreeTableVariant::Table, SubAccountListVariant::Outline => TreeTableVariant::Outline }))
                        .on_select(move |i: &u32| cx.emit(SubAccountListEvent::Select(*i)))
                )
                .child(
                    button().label(copy::SA_ADD()).variant(ButtonVariant::Quiet).on_press(move || cx.emit(SubAccountListEvent::Add))
                )
        })
    })
}
