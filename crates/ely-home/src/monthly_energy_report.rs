//! 1576 MonthlyEnergyReport: the month's energy report: the totals, where the energy went as a pie, and a key to download it. (compose 7fde77d6)

use ely_nsh_base::{ButtonVariant, HeadingVariant, KpiStripVariant, PieChartVariant, Size, StackVariant, button, heading, kpi_strip, pie_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MonthlyEnergyReport`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MonthlyEnergyReportProps {
    /// The month.
    #[prop(default)]
    pub month: Prop<SharedString>,
    /// The energy used, produced, exported and the cost, as shown.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// The kWh used by heating, hot water, appliances, lighting and the car.
    #[prop(default)]
    pub shares: Prop<Vec<f64>>,
    /// A pie or donut.
    #[prop(default)]
    pub variant: Prop<MonthlyEnergyReportVariant>,
}

/// The looks of [`MonthlyEnergyReport`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MonthlyEnergyReportVariant {
    /// A pie.
    #[default]
    Pie,
    /// A donut.
    Donut,
}

/// What a [`MonthlyEnergyReport`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MonthlyEnergyReportEvent {
    /// Download was pressed.
    Download,
}

/// the month's energy report: the totals, where the energy went as a pie, and a key to download it.
#[component]
pub fn MonthlyEnergyReport(props: MonthlyEnergyReportProps, cx: Scope<MonthlyEnergyReportEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(props.month).variant(HeadingVariant::Title)
                        )
                        .child(
                            button().label(copy::MR_DOWNLOAD()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(MonthlyEnergyReportEvent::Download))
                        )
                )
                .child(
                    kpi_strip().label(copy::MR_TOTALS()).items(split(copy::MR_ITEMS())).values(props.values).variant(KpiStripVariant::Ink)
                )
                .child(
                    pie_chart().label(copy::MR_WHERE()).slices(split(copy::MR_SLICES())).values(props.shares).unit(copy::MR_UNIT()).total(copy::MR_TOTAL())
                        .variant(Prop::bind(move || match props.variant.get() { MonthlyEnergyReportVariant::Pie => PieChartVariant::Pie, MonthlyEnergyReportVariant::Donut => PieChartVariant::Donut }))
                )
        })
    })
}
