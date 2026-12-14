//! 0810 CarbonFootprintCard: the emissions from shipping: the total in tonnes of CO2e, the share by mode as a donut, per shipment with its trend, and how it was worked out. (compose ad5a89da)

use ely_nsh_base::{CardVariant, DescriptionListVariant, PieChartVariant, Size, StackVariant, StatCardVariant, card, description_list, number_display, pie_chart, stack, stat_card};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CarbonFootprintCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CarbonFootprintCardProps {
    /// Tonnes of CO2e this period.
    #[prop(default)]
    pub total: Prop<f64>,
    /// Tonnes by road, rail, sea and air.
    #[prop(default)]
    pub modes: Prop<Vec<f64>>,
    /// Kilograms per shipment.
    #[prop(default)]
    pub per_shipment: Prop<SharedString>,
    /// Per shipment against last period, signed.
    #[prop(default)]
    pub change: Prop<SharedString>,
    /// Standard, scope and data source.
    #[prop(default)]
    pub method: Prop<Vec<SharedString>>,
    /// A donut or pie.
    #[prop(default)]
    pub variant: Prop<CarbonFootprintCardVariant>,
}

/// The looks of [`CarbonFootprintCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CarbonFootprintCardVariant {
    /// A donut.
    #[default]
    Donut,
    /// A pie.
    Pie,
}

/// the emissions from shipping: the total in tonnes of CO2e, the share by mode as a donut, per shipment with its trend, and how it was worked out.
#[component]
pub fn CarbonFootprintCard(props: CarbonFootprintCardProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            card().title(copy::CE_TITLE()).variant(CardVariant::Outline)
                .child(
                    number_display().label(copy::CE_TOTAL()).value(props.total).decimals(1).unit(copy::CE_TONNES()).size(Size::Large)
                )
                .child(
                    stack().variant(StackVariant::Fold)
                        .child(
                            pie_chart().label(copy::CE_MODES()).slices(split(copy::CE_MODE_NAMES())).values(props.modes).unit(copy::CE_TONNES()).total(copy::CE_SUM())
                                .variant(Prop::bind(move || match props.variant.get() { CarbonFootprintCardVariant::Donut => PieChartVariant::Donut, CarbonFootprintCardVariant::Pie => PieChartVariant::Pie }))
                        )
                        .child(
                            stat_card().label(copy::CE_PER()).value(props.per_shipment).delta(props.change).up(copy::CE_UP()).down(copy::CE_DOWN()).period(copy::CE_PERIOD()).variant(StatCardVariant::Plate)
                        )
                )
                .child(
                    description_list().title(copy::CE_METHOD()).terms(split(copy::CE_TERMS())).details(props.method).variant(DescriptionListVariant::Rows)
                )
        })
    })
}
