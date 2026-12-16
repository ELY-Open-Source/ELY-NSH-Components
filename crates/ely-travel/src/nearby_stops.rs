//! 1762 NearbyStops: stops near the user: keys to show bus, tram or rail, and the stops with their distance and lines. (compose cd2e5442)

use ely_nsh_base::{HeadingVariant, ListVariant, SegmentedControlVariant, Size, StackVariant, heading, list, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`NearbyStops`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct NearbyStopsProps {
    /// The stops, nearest first.
    #[prop(default)]
    pub stops: Prop<Vec<SharedString>>,
    /// Each stop's distance and lines.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// The mode shown.
    #[prop(default)]
    pub mode: Prop<u32>,
    /// Rows or an index.
    #[prop(default)]
    pub variant: Prop<NearbyStopsVariant>,
}

/// The looks of [`NearbyStops`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum NearbyStopsVariant {
    /// Rows.
    #[default]
    Rows,
    /// An index.
    Index,
}

/// What a [`NearbyStops`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NearbyStopsEvent {
    /// Another mode was picked.
    #[args(mode)]
    Mode(u32),
    /// A stop was picked.
    #[args(stop)]
    Select(u32),
}

/// stops near the user: keys to show bus, tram or rail, and the stops with their distance and lines.
#[component]
pub fn NearbyStops(props: NearbyStopsProps, cx: Scope<NearbyStopsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::NS_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    segmented_control().label(copy::NS_MODE()).items(split(copy::NS_MODES())).value(props.mode).variant(SegmentedControlVariant::Solid).size(Size::Small)
                        .on_change(move |i: &u32| cx.emit(NearbyStopsEvent::Mode(*i)))
                )
                .child(
                    list().label(copy::NS_STOPS()).items(props.stops).descriptions(props.details).empty(copy::NS_EMPTY())
                        .variant(Prop::bind(move || match props.variant.get() { NearbyStopsVariant::Rows => ListVariant::Rows, NearbyStopsVariant::Index => ListVariant::Index }))
                        .on_select(move |i: &u32| cx.emit(NearbyStopsEvent::Select(*i)))
                )
        })
    })
}
