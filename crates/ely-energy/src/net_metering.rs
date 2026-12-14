//! 2380 NetMetering: net metering: the net energy this period, energy imported and exported month by month, and the credits banked. (compose df1b3680)

use ely_nsh_base::{DescriptionListVariant, LineChartVariant, NumberDisplayVariant, StackVariant, description_list, line_chart, number_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`NetMetering`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct NetMeteringProps {
    /// Net energy this period, in kWh; export above zero.
    #[prop(default)]
    pub net: Prop<f64>,
    /// The months.
    #[prop(default)]
    pub months: Prop<Vec<SharedString>>,
    /// Imported and exported, one value per month.
    #[prop(default)]
    pub flows: Prop<Vec<Vec<f64>>>,
    /// Credits banked and when they roll over.
    #[prop(default)]
    pub credits: Prop<Vec<SharedString>>,
    /// Areas or lines.
    #[prop(default)]
    pub variant: Prop<NetMeteringVariant>,
}

/// The looks of [`NetMetering`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum NetMeteringVariant {
    /// Areas.
    #[default]
    Area,
    /// Lines.
    Line,
}

/// net metering: the net energy this period, energy imported and exported month by month, and the credits banked.
#[component]
pub fn NetMetering(props: NetMeteringProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    number_display().value(props.net).decimals(0).label(copy::NM_NET()).unit(copy::NM_KWH()).variant(NumberDisplayVariant::Delta)
                )
                .child(
                    line_chart().label(copy::NM_TITLE()).series(split(copy::NM_SERIES())).values(props.flows).ticks(props.months).unit(copy::NM_KWH())
                        .variant(Prop::bind(move || match props.variant.get() { NetMeteringVariant::Area => LineChartVariant::Area, NetMeteringVariant::Line => LineChartVariant::Line }))
                )
                .child(
                    description_list().title(copy::NM_CREDITS()).terms(split(copy::NM_TERMS())).details(props.credits).variant(DescriptionListVariant::Rows)
                )
        })
    })
}
