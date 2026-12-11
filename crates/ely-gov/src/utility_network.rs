//! 2448 UtilityNetwork: the underground utility network: the open leak count in a badge, and the networks broken down into their lines with size, depth and state. (compose c2140cde)

use ely_base::{BadgeVariant, PanelVariant, TreeTableVariant, badge, panel, tree_table};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`UtilityNetwork`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct UtilityNetworkProps {
    /// Each line: name, kind, size, depth, state.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Each row's depth in the outline.
    #[prop(default)]
    pub depths: Prop<Vec<u32>>,
    /// Open leaks.
    #[prop(default)]
    pub leaks: Prop<u32>,
    /// A table or an outline.
    #[prop(default)]
    pub variant: Prop<UtilityNetworkVariant>,
}

/// The looks of [`UtilityNetwork`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum UtilityNetworkVariant {
    /// A table.
    #[default]
    Table,
    /// An outline.
    Outline,
}

/// What a [`UtilityNetwork`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum UtilityNetworkEvent {
    /// A line was chosen.
    #[args(line)]
    Select(u32),
}

/// the underground utility network: the open leak count in a badge, and the networks broken down into their lines with size, depth and state.
#[component]
pub fn UtilityNetwork(props: UtilityNetworkProps, cx: Scope<UtilityNetworkEvent>) -> impl IntoElement {
    let split = |s: &'static str| s.split(" | ").map(SharedString::from).collect::<Vec<_>>();
    panel().title(copy::UN_TITLE).meta(copy::UN_META).variant(PanelVariant::Ruled)
        .child(
            badge().label(Prop::bind(move || SharedString::from(copy::UN_LEAKS.replace("{n}", &props.leaks.get().to_string()))))
                .variant(Prop::bind(move || if props.leaks.get() > 0 { BadgeVariant::Live } else { BadgeVariant::Outline }))
        )
        .child(
            tree_table().label(copy::UN_LINES).columns(split(copy::UN_COLUMNS)).rows(props.rows).depths(props.depths)
                .variant(Prop::bind(move || match props.variant.get() { UtilityNetworkVariant::Table => TreeTableVariant::Table, UtilityNetworkVariant::Outline => TreeTableVariant::Outline }))
                .on_select(move |i: &u32| cx.emit(UtilityNetworkEvent::Select(*i)))
        )
}
