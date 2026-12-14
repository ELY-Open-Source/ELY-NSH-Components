//! 0705 TrackingSearch: a tracking number looked up from a field, too short a number refused under it, and the recent numbers below to look up again. (compose ad5a89da)

use ely_nsh_base::{CalloutVariant, ListVariant, SearchFieldVariant, Size, StackVariant, callout, list, search_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TrackingSearch`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TrackingSearchProps {
    /// Numbers looked up before, newest first.
    #[prop(default)]
    pub recent: Prop<Vec<SharedString>>,
    /// An outlined or quiet field.
    #[prop(default)]
    pub variant: Prop<TrackingSearchVariant>,
    /// The field's size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`TrackingSearch`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TrackingSearchVariant {
    /// An outlined field.
    #[default]
    Outline,
    /// A quiet field.
    Quiet,
}

/// What a [`TrackingSearch`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TrackingSearchEvent {
    /// A number was looked up.
    #[args(number)]
    Track(String),
}

/// a tracking number looked up from a field, too short a number refused under it, and the recent numbers below to look up again.
#[component]
pub fn TrackingSearch(props: TrackingSearchProps, cx: Scope<TrackingSearchEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let bad = signal(false);
            let refusal = dynamic(move || if bad.get() { callout().title(copy::TS_SHORT()).body(copy::TS_SHORT_BODY()).variant(CalloutVariant::Warning).into_element() } else { stack().into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::TS_LABEL()).placeholder(copy::TS_PLACEHOLDER()).clear(copy::TS_CLEAR()).size(props.size)
                        .variant(Prop::bind(move || match props.variant.get() { TrackingSearchVariant::Outline => SearchFieldVariant::Outline, TrackingSearchVariant::Quiet => SearchFieldVariant::Quiet }))
                        .on_submit(move |q: &String| { let q = q.trim().to_string(); bad.set(q.len() < 8); if q.len() >= 8 { cx.emit(TrackingSearchEvent::Track(q)) } })
                        .on_clear(move || bad.set(false))
                )
                .child(
                    refusal
                )
                .child(
                    list().label(copy::TS_RECENT()).items(props.recent).empty(copy::TS_NONE()).variant(ListVariant::Index).size(Size::Small)
                        .on_select(move |i: &u32| if let Some(n) = props.recent.with(|r| r.get(*i as usize).cloned()) { cx.emit(TrackingSearchEvent::Track(n.to_string())) })
                )
        })
    })
}
