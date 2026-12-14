//! 0377 CryptoTicker: a coin's price with its 24-hour change and sparkline on a stat card, the trading pair on a badge and the feed lamp. (compose b5d59089)

use ely_nsh_base::{BadgeVariant, LedIndicatorVariant, Size, StackVariant, StatCardVariant, badge, led_indicator, stack, stat_card};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CryptoTicker`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CryptoTickerProps {
    /// The trading pair.
    #[prop(default)]
    pub pair: Prop<SharedString>,
    /// The last price, as the caller writes it.
    #[prop(default)]
    pub price: Prop<SharedString>,
    /// The 24-hour change, signed.
    #[prop(default)]
    pub change: Prop<SharedString>,
    /// Prices over 24 hours.
    #[prop(default)]
    pub trend: Prop<Vec<f32>>,
    /// The feed is streaming.
    #[prop(default)]
    pub live: Prop<bool>,
    /// Plate or ink card.
    #[prop(default)]
    pub variant: Prop<CryptoTickerVariant>,
}

/// The looks of [`CryptoTicker`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CryptoTickerVariant {
    /// A plate card.
    #[default]
    Plate,
    /// An inverted card.
    Ink,
}

/// a coin's price with its 24-hour change and sparkline on a stat card, the trading pair on a badge and the feed lamp.
#[component]
pub fn CryptoTicker(props: CryptoTickerProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            badge().label(props.pair).variant(BadgeVariant::Outline).size(Size::Small)
                        )
                        .child(
                            led_indicator().label(copy::CT_FEED()).lit(props.live).on(copy::CT_LIVE()).off(copy::CT_STALE()).variant(LedIndicatorVariant::Signal).size(Size::Small)
                        )
                )
                .child(
                    stat_card().label(copy::CT_PRICE()).value(props.price).delta(props.change).up(copy::CT_UP()).down(copy::CT_DOWN()).period(copy::CT_PERIOD()).trend(props.trend)
                        .variant(Prop::bind(move || match props.variant.get() { CryptoTickerVariant::Plate => StatCardVariant::Plate, CryptoTickerVariant::Ink => StatCardVariant::Ink }))
                )
        })
    })
}
