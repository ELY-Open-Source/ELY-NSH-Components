//! 0378 MarketStatusBadge: the session's state on a lamp and badge with a countdown to the next open or close. (compose b5d59089)

use ely_nsh_base::{BadgeVariant, CountdownVariant, LedIndicatorVariant, Size, StackVariant, badge, countdown, led_indicator, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MarketStatusBadge`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MarketStatusBadgeProps {
    /// The exchange, as the caller writes it.
    #[prop(default)]
    pub market: Prop<SharedString>,
    /// The session is open.
    #[prop(default)]
    pub open: Prop<bool>,
    /// When the session next changes, in Unix milliseconds.
    #[prop(default)]
    pub next: Prop<f64>,
    /// Inline or segmented countdown.
    #[prop(default)]
    pub variant: Prop<MarketStatusBadgeVariant>,
    /// The badge size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`MarketStatusBadge`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MarketStatusBadgeVariant {
    /// An inline countdown.
    #[default]
    Inline,
    /// A segmented countdown.
    Segments,
}

/// the session's state on a lamp and badge with a countdown to the next open or close.
#[component]
pub fn MarketStatusBadge(props: MarketStatusBadgeProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let units: Vec<SharedString> = [copy::MS_HOURS(), copy::MS_MINUTES(), copy::MS_SECONDS()].map(SharedString::from).to_vec();
            stack().variant(StackVariant::Row).size(props.size)
                .child(
                    led_indicator().label(props.market).lit(props.open).on(copy::MS_OPEN()).off(copy::MS_CLOSED()).variant(LedIndicatorVariant::Accent).size(props.size)
                )
                .child(
                    badge().label(Prop::bind(move || SharedString::from(if props.open.get() { copy::MS_OPEN() } else { copy::MS_CLOSED() }))).variant(Prop::bind(move || if props.open.get() { BadgeVariant::Live } else { BadgeVariant::Outline })).size(props.size)
                )
                .child(
                    countdown().target(props.next).units(units).done(copy::MS_CHANGING()).size(props.size)
                        .label(Prop::bind(move || SharedString::from(if props.open.get() { copy::MS_CLOSES_IN() } else { copy::MS_OPENS_IN() })))
                        .variant(Prop::bind(move || match props.variant.get() { MarketStatusBadgeVariant::Inline => CountdownVariant::Inline, MarketStatusBadgeVariant::Segments => CountdownVariant::Segments }))
                )
        })
    })
}
