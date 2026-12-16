//! 1751 StopDetail: one stop: its name and code, the next departures on a rail with the first marked due, and a key to save the stop. (compose cd2e5442)

use ely_nsh_base::{HeadingVariant, IconButtonVariant, IconGlyph, StackVariant, TimelineVariant, heading, icon_button, stack, timeline};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`StopDetail`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StopDetailProps {
    /// The stop's name.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The stop's code.
    #[prop(default)]
    pub code: Prop<SharedString>,
    /// Where the next departures go.
    #[prop(default)]
    pub destinations: Prop<Vec<SharedString>>,
    /// When each leaves.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// The line of each.
    #[prop(default)]
    pub lines: Prop<Vec<SharedString>>,
    /// Rail or ledger.
    #[prop(default)]
    pub variant: Prop<StopDetailVariant>,
}

/// The looks of [`StopDetail`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StopDetailVariant {
    /// A rail.
    #[default]
    Rail,
    /// A ledger.
    Ledger,
}

/// What a [`StopDetail`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StopDetailEvent {
    /// Save stop was pressed.
    Save,
}

/// one stop: its name and code, the next departures on a rail with the first marked due, and a key to save the stop.
#[component]
pub fn StopDetail(props: StopDetailProps, cx: Scope<StopDetailEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(props.name).index(props.code).variant(HeadingVariant::Title)
                        )
                        .child(
                            icon_button().glyph(IconGlyph::Plus).label(copy::SD_SAVE()).variant(IconButtonVariant::Outline).on_press(move || cx.emit(StopDetailEvent::Save))
                        )
                )
                .child(
                    timeline().label(copy::SD_NEXT()).events(props.destinations).times(props.times).details(props.lines).now(copy::SD_DUE()).current(0u32)
                        .variant(Prop::bind(move || match props.variant.get() { StopDetailVariant::Rail => TimelineVariant::Rail, StopDetailVariant::Ledger => TimelineVariant::Ledger }))
                )
        })
    })
}
