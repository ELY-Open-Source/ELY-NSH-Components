//! 1643 WaypointList: the stops on the way, in order with the arrival at each, and a key to add one. (compose eaaaed5c)

use ely_nsh_base::{ListVariant, Size, StackVariant, button, list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WaypointList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WaypointListProps {
    /// The stops, in order.
    #[prop(default)]
    pub stops: Prop<Vec<SharedString>>,
    /// The arrival at each.
    #[prop(default)]
    pub arrivals: Prop<Vec<SharedString>>,
    /// Rows or an index.
    #[prop(default)]
    pub variant: Prop<WaypointListVariant>,
}

/// The looks of [`WaypointList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WaypointListVariant {
    /// Rows.
    #[default]
    Rows,
    /// An index.
    Index,
}

/// What a [`WaypointList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WaypointListEvent {
    /// A stop was picked.
    #[args(stop)]
    Pick(u32),
    /// Add stop was pressed.
    Add,
}

/// the stops on the way, in order with the arrival at each, and a key to add one.
#[component]
pub fn WaypointList(props: WaypointListProps, cx: Scope<WaypointListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    list().label(copy::WL_LABEL()).items(props.stops).descriptions(props.arrivals).empty(copy::WL_EMPTY())
                        .variant(Prop::bind(move || match props.variant.get() { WaypointListVariant::Rows => ListVariant::Rows, WaypointListVariant::Index => ListVariant::Index }))
                        .on_select(move |i: &u32| cx.emit(WaypointListEvent::Pick(*i)))
                )
                .child(
                    button().label(copy::WL_ADD()).size(Size::Small).on_press(move || cx.emit(WaypointListEvent::Add))
                )
        })
    })
}
