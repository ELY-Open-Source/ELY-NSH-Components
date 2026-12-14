//! 2161 TradeWindow: trading with another player: what each side puts up with coin added, a lock on each side, and the trade going through once both have accepted. (compose d6285785)

use ely_nsh_base::{CaptionVariant, LedIndicatorVariant, ListVariant, NumberFieldVariant, NumberRange, PanelVariant, Size, StackVariant, ToggleButtonVariant, caption, led_indicator, list, number_field, panel, stack, toggle_button};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TradeWindow`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TradeWindowProps {
    /// Who the trade is with.
    #[prop(default)]
    pub partner: Prop<SharedString>,
    /// What this player offers.
    #[prop(default)]
    pub mine: Prop<Vec<SharedString>>,
    /// What the other player offers.
    #[prop(default)]
    pub theirs: Prop<Vec<SharedString>>,
    /// Coin the other player adds.
    #[prop(default)]
    pub their_coin: Prop<f64>,
    /// Whether the other player has accepted.
    #[prop(default)]
    pub locked: Prop<bool>,
    /// Ruled or inset panels.
    #[prop(default)]
    pub variant: Prop<TradeWindowVariant>,
}

/// The looks of [`TradeWindow`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TradeWindowVariant {
    /// Ruled panels.
    #[default]
    Ruled,
    /// Inset panels.
    Inset,
}

/// What a [`TradeWindow`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TradeWindowEvent {
    /// This player's coin changed.
    #[args(coin)]
    Coin(f64),
    /// This player accepted or withdrew.
    #[args(accepted)]
    Accept(bool),
}

/// trading with another player: what each side puts up with coin added, a lock on each side, and the trade going through once both have accepted.
#[component]
pub fn TradeWindow(props: TradeWindowProps, cx: Scope<TradeWindowEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let coin = signal(0.0f64);
            let look = move || match props.variant.get() { TradeWindowVariant::Ruled => PanelVariant::Ruled, TradeWindowVariant::Inset => PanelVariant::Inset };
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            panel().title(copy::TW_YOU()).variant(Prop::bind(look))
                                .child(
                                    list().label(copy::TW_YOU()).items(props.mine).empty(copy::TW_NOTHING()).variant(ListVariant::Rows).size(Size::Small)
                                )
                                .child(
                                    number_field().label(copy::TW_COIN()).value(Prop::bind(move || coin.get())).range(NumberRange::new(0.0, 1_000_000.0, 1.0)).variant(NumberFieldVariant::Spin).size(Size::Small)
                                        .on_change(move |v: &f64| { coin.set(*v); cx.emit(TradeWindowEvent::Coin(*v)) })
                                )
                        )
                        .child(
                            panel().title(props.partner).variant(Prop::bind(look))
                                .child(
                                    list().label(props.partner).items(props.theirs).empty(copy::TW_NOTHING()).variant(ListVariant::Rows).size(Size::Small)
                                )
                                .child(
                                    caption().text(Prop::bind(move || SharedString::from(copy::TW_THEIR_COIN().replace("{n}", &format!("{:.0}", props.their_coin.get()))))).variant(CaptionVariant::Note)
                                )
                        )
                )
                .child(
                    led_indicator().label(copy::TW_THEY_ACCEPTED()).lit(props.locked).on(copy::TW_YES()).off(copy::TW_NO()).variant(LedIndicatorVariant::Signal)
                )
                .child(
                    toggle_button().label(copy::TW_ACCEPT()).variant(ToggleButtonVariant::Accent).on_change(move |v: &bool| cx.emit(TradeWindowEvent::Accept(*v)))
                )
        })
    })
}
