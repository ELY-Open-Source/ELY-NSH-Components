//! 0792 DriverEarnings: what a driver has earned: today's total with its trend, each day of the week as bars, the split into base, tips and bonus, and a key to cash out. (compose ad5a89da)

use ely_nsh_base::{BarChartVariant, ButtonVariant, DescriptionListVariant, StackVariant, StatCardVariant, bar_chart, button, description_list, stack, stat_card};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DriverEarnings`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DriverEarningsProps {
    /// Today's earnings, with currency.
    #[prop(default)]
    pub today: Prop<SharedString>,
    /// Each day's earnings this week.
    #[prop(default)]
    pub week: Prop<Vec<f64>>,
    /// Base, tips and bonus.
    #[prop(default)]
    pub split: Prop<Vec<SharedString>>,
    /// Recent days' earnings.
    #[prop(default)]
    pub trend: Prop<Vec<f32>>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Plate or ink figure.
    #[prop(default)]
    pub variant: Prop<DriverEarningsVariant>,
}

/// The looks of [`DriverEarnings`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DriverEarningsVariant {
    /// A plate figure.
    #[default]
    Plate,
    /// An ink figure.
    Ink,
}

/// What a [`DriverEarnings`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DriverEarningsEvent {
    /// Cashing out was asked for.
    CashOut,
}

/// what a driver has earned: today's total with its trend, each day of the week as bars, the split into base, tips and bonus, and a key to cash out.
#[component]
pub fn DriverEarnings(props: DriverEarningsProps, cx: Scope<DriverEarningsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let words = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stat_card().label(copy::DE_TODAY()).value(props.today).up(copy::DE_UP()).down(copy::DE_DOWN()).trend(props.trend)
                        .variant(Prop::bind(move || match props.variant.get() { DriverEarningsVariant::Plate => StatCardVariant::Plate, DriverEarningsVariant::Ink => StatCardVariant::Ink }))
                )
                .child(
                    bar_chart().label(copy::DE_WEEK()).series(words(copy::DE_SERIES())).categories(words(copy::DE_DAYS())).values(Prop::bind(move || vec![props.week.get()])).unit(props.currency).variant(BarChartVariant::Grouped)
                )
                .child(
                    description_list().title(copy::DE_SPLIT()).terms(words(copy::DE_TERMS())).details(props.split).variant(DescriptionListVariant::Cells)
                )
                .child(
                    button().label(copy::DE_CASH_OUT()).variant(ButtonVariant::Primary).on_press(move || cx.emit(DriverEarningsEvent::CashOut))
                )
        })
    })
}
