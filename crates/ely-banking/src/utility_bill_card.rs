//! 0538 UtilityBillCard: a utility bill: the provider and due date on a card, use over recent months as bars, autopay switched on the card, paid with its key. (compose 4b766c6f)

use ely_nsh_base::{BarChartVariant, CardVariant, Size, SwitchVariant, bar_chart, card, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`UtilityBillCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct UtilityBillCardProps {
    /// The utility provider.
    #[prop(default)]
    pub provider: Prop<SharedString>,
    /// The amount and due date, as the caller writes them.
    #[prop(default)]
    pub due: Prop<SharedString>,
    /// The month names.
    #[prop(default)]
    pub months: Prop<Vec<SharedString>>,
    /// Use per month.
    #[prop(default)]
    pub usage: Prop<Vec<f64>>,
    /// The unit of use.
    #[prop(default)]
    pub unit: Prop<SharedString>,
    /// Outlined or ink card.
    #[prop(default)]
    pub variant: Prop<UtilityBillCardVariant>,
}

/// The looks of [`UtilityBillCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum UtilityBillCardVariant {
    /// An outlined card.
    #[default]
    Outline,
    /// An inverted card.
    Ink,
}

/// What a [`UtilityBillCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum UtilityBillCardEvent {
    /// Paying was asked for.
    Pay,
    /// Autopay was switched.
    #[args(on)]
    AutoPay(bool),
}

/// a utility bill: the provider and due date on a card, use over recent months as bars, autopay switched on the card, paid with its key.
#[component]
pub fn UtilityBillCard(props: UtilityBillCardProps, cx: Scope<UtilityBillCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            card().title(props.provider).body(props.due).action(copy::UT_PAY())
                .variant(Prop::bind(move || match props.variant.get() { UtilityBillCardVariant::Outline => CardVariant::Outline, UtilityBillCardVariant::Ink => CardVariant::Ink }))
                .on_action(move || cx.emit(UtilityBillCardEvent::Pay))
                .child(
                    bar_chart().label(copy::UT_USAGE()).series(vec![SharedString::from(copy::UT_USAGE())]).categories(props.months).unit(props.unit).variant(BarChartVariant::Grouped)
                        .values(Prop::bind(move || vec![props.usage.get()]))
                )
                .child(
                    switch().label(copy::UT_AUTOPAY()).hint(copy::UT_AUTOPAY_HINT()).on(copy::UT_ON()).off(copy::UT_OFF()).variant(SwitchVariant::Dot).size(Size::Small)
                        .on_change(move |v: &bool| cx.emit(UtilityBillCardEvent::AutoPay(*v)))
                )
        })
    })
}
