//! 1758 TapCardBalance: the travel card's balance: the money left, a lamp when it runs low, keys to top up set amounts, and a switch to top up by itself. (compose f117ead0)

use ely_nsh_base::{ButtonGroupVariant, LedIndicatorVariant, NumberDisplayVariant, PanelVariant, Size, StackVariant, SwitchVariant, button_group, led_indicator, number_display, panel, stack, switch};
use nsh_core::prelude::*;

use crate::copy;

const LOW: f64 = 5.0;

/// The props of [`TapCardBalance`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TapCardBalanceProps {
    /// The money left.
    #[prop(default)]
    pub balance: Prop<f64>,
    /// The card's number, as shown.
    #[prop(default)]
    pub card: Prop<SharedString>,
    /// It tops up by itself.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// Plain or signed readout.
    #[prop(default)]
    pub variant: Prop<TapCardBalanceVariant>,
}

/// The looks of [`TapCardBalance`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TapCardBalanceVariant {
    /// A plain readout.
    #[default]
    Plain,
    /// A signed readout.
    Delta,
}

/// What a [`TapCardBalance`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TapCardBalanceEvent {
    /// A top-up key was pressed.
    #[args(amount)]
    TopUp(u32),
    /// Auto top-up was switched.
    #[args(on)]
    Auto(bool),
}

/// the travel card's balance: the money left, a lamp when it runs low, keys to top up set amounts, and a switch to top up by itself.
#[component]
pub fn TapCardBalance(props: TapCardBalanceProps, cx: Scope<TapCardBalanceEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::TB_TITLE()).meta(props.card).variant(PanelVariant::Inset)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            number_display().label(copy::TB_BALANCE()).value(props.balance).decimals(2u32).unit(copy::TB_CURRENCY()).size(Size::Large)
                                .variant(Prop::bind(move || match props.variant.get() { TapCardBalanceVariant::Plain => NumberDisplayVariant::Plain, TapCardBalanceVariant::Delta => NumberDisplayVariant::Delta }))
                        )
                        .child(
                            led_indicator().label(copy::TB_LOW()).lit(Prop::bind(move || props.balance.get() < LOW)).on(copy::TB_LOW_ON()).off(copy::TB_LOW_OFF()).variant(LedIndicatorVariant::Signal)
                        )
                )
                .child(
                    button_group().label(copy::TB_TOP_UP()).items(split(copy::TB_AMOUNTS())).variant(ButtonGroupVariant::Primary).on_press(move |i: &u32| cx.emit(TapCardBalanceEvent::TopUp(*i)))
                )
                .child(
                    switch().label(copy::TB_AUTO()).hint(copy::TB_AUTO_HINT()).on(copy::TB_ON()).off(copy::TB_OFF()).checked(props.checked).variant(SwitchVariant::Fill)
                        .on_change(move |v: &bool| cx.emit(TapCardBalanceEvent::Auto(*v)))
                )
        })
    })
}
