//! 2301 BreakerStatus: one breaker: a lamp while it is closed, when it last operated, its ratings, and a held key to trip or close it. (compose df1b3680)

use ely_nsh_base::{DescriptionListVariant, HoldButtonVariant, LedIndicatorVariant, RelativeTimeVariant, StackVariant, description_list, hold_button, led_indicator, relative_time, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BreakerStatus`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BreakerStatusProps {
    /// The breaker.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Closed.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// The last operation, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub operated: Prop<f64>,
    /// Rated current, voltage and breaking current.
    #[prop(default)]
    pub ratings: Prop<Vec<SharedString>>,
    /// An accent or ink lamp.
    #[prop(default)]
    pub variant: Prop<BreakerStatusVariant>,
}

/// The looks of [`BreakerStatus`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BreakerStatusVariant {
    /// An accent lamp.
    #[default]
    Accent,
    /// An ink lamp.
    Ink,
}

/// What a [`BreakerStatus`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BreakerStatusEvent {
    /// Trip was held.
    Trip,
    /// Close was held.
    Close,
}

/// one breaker: a lamp while it is closed, when it last operated, its ratings, and a held key to trip or close it.
#[component]
pub fn BreakerStatus(props: BreakerStatusProps, cx: Scope<BreakerStatusEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            led_indicator().label(props.name).lit(props.checked).on(copy::BS_CLOSED()).off(copy::BS_OPEN())
                                .variant(Prop::bind(move || match props.variant.get() { BreakerStatusVariant::Accent => LedIndicatorVariant::Accent, BreakerStatusVariant::Ink => LedIndicatorVariant::Ink }))
                        )
                        .child(
                            relative_time().time(props.operated).label(copy::BS_SINCE()).units(split(copy::BS_UNITS())).variant(RelativeTimeVariant::Stamp)
                        )
                )
                .child(
                    description_list().title(copy::BS_RATINGS()).terms(split(copy::BS_TERMS())).details(props.ratings).variant(DescriptionListVariant::Cells)
                )
                .child(
                    hold_button().label(Prop::bind(move || SharedString::from(if props.checked.get() { copy::BS_TRIP() } else { copy::BS_CLOSE() }))).variant(HoldButtonVariant::Emergency)
                        .on_confirm(move || cx.emit(if props.checked.get_untracked() { BreakerStatusEvent::Trip } else { BreakerStatusEvent::Close }))
                )
        })
    })
}
