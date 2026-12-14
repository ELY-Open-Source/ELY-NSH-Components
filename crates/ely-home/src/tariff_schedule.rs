//! 1564 TariffSchedule: the electricity price through the day as bars, with each rate band and its price listed below. (compose 7fde77d6)

use ely_nsh_base::{BarChartVariant, DescriptionListVariant, StackVariant, bar_chart, description_list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TariffSchedule`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TariffScheduleProps {
    /// The hours.
    #[prop(default)]
    pub hours: Prop<Vec<SharedString>>,
    /// The price each hour.
    #[prop(default)]
    pub prices: Prop<Vec<f64>>,
    /// The price of the peak, standard and off-peak bands, as shown.
    #[prop(default)]
    pub rates: Prop<Vec<SharedString>>,
    /// Rows or cell list.
    #[prop(default)]
    pub variant: Prop<TariffScheduleVariant>,
}

/// The looks of [`TariffSchedule`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TariffScheduleVariant {
    /// Rows.
    #[default]
    Rows,
    /// Cells.
    Cells,
}

/// the electricity price through the day as bars, with each rate band and its price listed below.
#[component]
pub fn TariffSchedule(props: TariffScheduleProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    bar_chart().label(copy::TS_LABEL()).series(split(copy::TS_SERIES())).values(Prop::bind(move || vec![props.prices.get()])).categories(props.hours).unit(copy::TS_UNIT()).variant(BarChartVariant::Stacked)
                )
                .child(
                    description_list().title(copy::TS_BANDS()).terms(split(copy::TS_TERMS())).details(props.rates)
                        .variant(Prop::bind(move || match props.variant.get() { TariffScheduleVariant::Rows => DescriptionListVariant::Rows, TariffScheduleVariant::Cells => DescriptionListVariant::Cells }))
                )
        })
    })
}
