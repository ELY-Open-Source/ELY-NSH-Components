//! 0376 FxRateBoard: currency pairs on a board of segment readouts, bid and ask side by side, a pair's move flashing its lamp. (compose b5d59089)

use ely_nsh_base::{LedIndicatorVariant, PanelVariant, SegmentDisplayVariant, Size, StackVariant, led_indicator, panel, segment_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FxRateBoard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FxRateBoardProps {
    /// Pair names.
    #[prop(default)]
    pub pairs: Prop<Vec<SharedString>>,
    /// Bid and ask per pair, as the caller writes them.
    #[prop(default)]
    pub rates: Prop<Vec<Vec<SharedString>>>,
    /// Pairs whose last tick rose.
    #[prop(default)]
    pub rising: Prop<Vec<u32>>,
    /// LED or LCD segments.
    #[prop(default)]
    pub variant: Prop<FxRateBoardVariant>,
    /// The digit size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`FxRateBoard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FxRateBoardVariant {
    /// Lit LED segments.
    #[default]
    Led,
    /// Reflective LCD segments.
    Lcd,
}

/// currency pairs on a board of segment readouts, bid and ask side by side, a pair's move flashing its lamp.
#[component]
pub fn FxRateBoard(props: FxRateBoardProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let look = move || match props.variant.get() { FxRateBoardVariant::Led => SegmentDisplayVariant::Led, FxRateBoardVariant::Lcd => SegmentDisplayVariant::Lcd };
            let rows = dynamic(move || props.pairs.get().into_iter().enumerate().map(move |(i, pair)| {
                let rate = move |k: usize| props.rates.with(|r| r.get(i).and_then(|x| x.get(k).cloned()).unwrap_or_default());
                stack().variant(StackVariant::Row).size(props.size)
                    .child(led_indicator().label(pair.clone()).lit(Prop::bind(move || props.rising.with(|r| r.contains(&(i as u32))))).on(copy::FX_UP()).off(copy::FX_DOWN()).variant(LedIndicatorVariant::Signal).size(props.size))
                    .child(segment_display().label(copy::FX_BID()).value(Prop::bind(move || rate(0))).places(7u32).variant(Prop::bind(look)).size(props.size))
                    .child(segment_display().label(copy::FX_ASK()).value(Prop::bind(move || rate(1))).places(7u32).variant(Prop::bind(look)).size(props.size))
            }).collect::<Vec<_>>());
            panel().title(copy::FX_TITLE()).variant(PanelVariant::Ink)
                .child(
                    stack().variant(StackVariant::Column).size(props.size)
                        .child(rows)
                )
        })
    })
}
