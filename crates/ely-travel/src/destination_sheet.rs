//! 1730 DestinationSheet: where to go: a sheet that rises with a search box and the recent places under it. (compose cd2e5442)

use ely_nsh_base::{DrawerVariant, ListVariant, drawer, list, search_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DestinationSheet`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DestinationSheetProps {
    /// The sheet is up.
    #[prop(default)]
    pub open: Prop<bool>,
    /// The recent places.
    #[prop(default)]
    pub places: Prop<Vec<SharedString>>,
    /// Each place's address.
    #[prop(default)]
    pub addresses: Prop<Vec<SharedString>>,
    /// From the bottom or the side.
    #[prop(default)]
    pub variant: Prop<DestinationSheetVariant>,
}

/// The looks of [`DestinationSheet`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DestinationSheetVariant {
    /// From the bottom.
    #[default]
    Bottom,
    /// From the right side.
    Side,
}

/// What a [`DestinationSheet`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DestinationSheetEvent {
    /// A search was sent.
    #[args(query)]
    Search(String),
    /// A recent place was picked.
    #[args(place)]
    Pick(u32),
    /// The sheet was closed.
    Close,
}

/// where to go: a sheet that rises with a search box and the recent places under it.
#[component]
pub fn DestinationSheet(props: DestinationSheetProps, cx: Scope<DestinationSheetEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            drawer().open(props.open).title(copy::DT_TITLE()).close(copy::DT_CLOSE()).grabber(copy::DT_GRABBER())
                .variant(Prop::bind(move || match props.variant.get() { DestinationSheetVariant::Bottom => DrawerVariant::Bottom, DestinationSheetVariant::Side => DrawerVariant::Right }))
                .on_close(move || cx.emit(DestinationSheetEvent::Close))
                .child(
                    search_field().label(copy::DT_SEARCH()).placeholder(copy::DT_PLACEHOLDER()).clear(copy::DT_CLEAR()).on_submit(move |q: &String| cx.emit(DestinationSheetEvent::Search(q.clone())))
                )
                .child(
                    list().label(copy::DT_RECENT()).items(props.places).descriptions(props.addresses).empty(copy::DT_EMPTY()).variant(ListVariant::Rows)
                        .on_select(move |i: &u32| cx.emit(DestinationSheetEvent::Pick(*i)))
                )
        })
    })
}
