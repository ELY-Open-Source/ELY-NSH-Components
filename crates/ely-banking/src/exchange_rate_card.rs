//! 0491 ExchangeRateCard: a currency pair's rate in a window with its recent trace; an amount typed in shows what it buys at that rate. (compose 4b766c6f)

use ely_nsh_base::{MonoReadoutVariant, NumberFieldVariant, NumberRange, PanelVariant, StackVariant, mono_readout, number_display, number_field, panel, sparkline, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ExchangeRateCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ExchangeRateCardProps {
    /// The currency sold.
    #[prop(default)]
    pub base: Prop<SharedString>,
    /// The currency bought.
    #[prop(default)]
    pub quote: Prop<SharedString>,
    /// Units of quote per unit of base.
    #[prop(default)]
    pub rate: Prop<f64>,
    /// The rate over recent days, oldest first.
    #[prop(default)]
    pub trend: Prop<Vec<f64>>,
    /// LCD or framed window.
    #[prop(default)]
    pub variant: Prop<ExchangeRateCardVariant>,
}

/// The looks of [`ExchangeRateCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ExchangeRateCardVariant {
    /// An LCD window.
    #[default]
    Lcd,
    /// A framed window.
    Frame,
}

/// a currency pair's rate in a window with its recent trace; an amount typed in shows what it buys at that rate.
#[component]
pub fn ExchangeRateCard(props: ExchangeRateCardProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let amount = signal(100.0f64);
            panel().variant(PanelVariant::Ruled)
                .title(Prop::bind(move || SharedString::from(copy::ER_PAIR().replace("{base}", &props.base.get()).replace("{quote}", &props.quote.get()))))
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            mono_readout().label(copy::ER_RATE()).places(8).value(Prop::bind(move || SharedString::from(format!("{:.4}", props.rate.get()))))
                                .variant(Prop::bind(move || match props.variant.get() { ExchangeRateCardVariant::Lcd => MonoReadoutVariant::Lcd, ExchangeRateCardVariant::Frame => MonoReadoutVariant::Frame }))
                        )
                        .child(
                            sparkline().label(copy::ER_TREND()).values(props.trend)
                        )
                )
                .child(
                    number_field().label(Prop::bind(move || SharedString::from(copy::ER_AMOUNT().replace("{base}", &props.base.get())))).value(Prop::bind(move || amount.get()))
                        .range(NumberRange::new(0.0, 1e9, 0.01)).variant(NumberFieldVariant::Currency)
                        .on_change(move |v: &f64| amount.set(*v))
                )
                .child(
                    number_display().label(copy::ER_GET()).unit(props.quote).decimals(2).value(Prop::bind(move || amount.get() * props.rate.get()))
                )
        })
    })
}
