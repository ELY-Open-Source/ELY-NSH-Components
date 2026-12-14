//! 2628 ContentPolicyLog: what content policies caught: the filters on with the match count, and each event with its time, policy, action and an excerpt. (compose 56501100)

use ely_nsh_base::{DataTableVariant, FilterBarVariant, Size, StackVariant, data_table, filter_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ContentPolicyLog`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ContentPolicyLogProps {
    /// The filters on.
    #[prop(default)]
    pub filters: Prop<Vec<SharedString>>,
    /// Each event: time, policy, action, excerpt.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// A strip or a tray.
    #[prop(default)]
    pub variant: Prop<ContentPolicyLogVariant>,
}

/// The looks of [`ContentPolicyLog`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ContentPolicyLogVariant {
    /// A strip.
    #[default]
    Strip,
    /// A tray.
    Tray,
}

/// What a [`ContentPolicyLog`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ContentPolicyLogEvent {
    /// A filter was removed.
    #[args(filter)]
    Remove(u32),
    /// All filters were cleared.
    Clear,
    /// An event was opened.
    #[args(event)]
    Open(u32),
}

/// what content policies caught: the filters on with the match count, and each event with its time, policy, action and an excerpt.
#[component]
pub fn ContentPolicyLog(props: ContentPolicyLogProps, cx: Scope<ContentPolicyLogEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    filter_bar().label(copy::CP_FILTERS()).filters(props.filters).add(copy::CP_ADD()).clear(copy::CP_CLEAR()).remove(copy::CP_REMOVE()).count(copy::CP_COUNT())
                        .results(Prop::bind(move || props.rows.with(|r| r.len()) as u32))
                        .variant(Prop::bind(move || match props.variant.get() { ContentPolicyLogVariant::Strip => FilterBarVariant::Strip, ContentPolicyLogVariant::Tray => FilterBarVariant::Tray }))
                        .on_remove(move |i: &u32| cx.emit(ContentPolicyLogEvent::Remove(*i)))
                        .on_clear(move || cx.emit(ContentPolicyLogEvent::Clear))
                )
                .child(
                    data_table().label(copy::CP_TITLE()).columns(split(copy::CP_COLUMNS())).rows(props.rows).empty(copy::CP_EMPTY()).sort(copy::CP_SORT()).variant(DataTableVariant::Ledger).size(Size::Small)
                        .on_select(move |i: &u32| cx.emit(ContentPolicyLogEvent::Open(*i)))
                )
        })
    })
}
