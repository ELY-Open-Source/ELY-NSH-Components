//! 2509 WasteCollection: bin collection at home: the time to the next pickup, the next date for each bin, and a switch for reminders. (compose 13cd6e1b)

use ely_nsh_base::{CardVariant, CountdownVariant, Size, card, countdown, list, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WasteCollection`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WasteCollectionProps {
    /// The next pickup, ms since the epoch.
    #[prop(default)]
    pub next: Prop<f64>,
    /// The bins.
    #[prop(default)]
    pub bins: Prop<Vec<SharedString>>,
    /// Each bin's next pickup.
    #[prop(default)]
    pub dates: Prop<Vec<SharedString>>,
    /// Reminders are on.
    #[prop(default)]
    pub alerts: Prop<bool>,
    /// Segments or inline.
    #[prop(default)]
    pub variant: Prop<WasteCollectionVariant>,
}

/// The looks of [`WasteCollection`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WasteCollectionVariant {
    /// Segments.
    #[default]
    Segments,
    /// Inline.
    Inline,
}

/// What a [`WasteCollection`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WasteCollectionEvent {
    /// Reminders were switched.
    #[args(on)]
    Remind(bool),
}

/// bin collection at home: the time to the next pickup, the next date for each bin, and a switch for reminders.
#[component]
pub fn WasteCollection(props: WasteCollectionProps, cx: Scope<WasteCollectionEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            card().title(copy::WC_TITLE()).meta(copy::WC_META()).variant(CardVariant::Outline)
                .child(
                    countdown().label(copy::WC_NEXT()).target(props.next).units(split(copy::WC_UNITS())).done(copy::WC_TODAY())
                        .variant(Prop::bind(move || match props.variant.get() { WasteCollectionVariant::Segments => CountdownVariant::Segments, WasteCollectionVariant::Inline => CountdownVariant::Inline }))
                )
                .child(
                    list().label(copy::WC_BINS()).items(props.bins).descriptions(props.dates).empty(copy::WC_NONE()).size(Size::Small)
                )
                .child(
                    switch().label(copy::WC_REMIND()).hint(copy::WC_REMIND_HINT()).on(copy::WC_ON()).off(copy::WC_OFF()).checked(props.alerts).on_change(move |b: &bool| cx.emit(WasteCollectionEvent::Remind(*b)))
                )
        })
    })
}
