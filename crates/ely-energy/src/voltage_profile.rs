//! 2304 VoltageProfile: bus voltages in per unit: a bar for each bus, and a table of the buses outside the band. (compose df1b3680)

use ely_nsh_base::{BarChartVariant, DataTableVariant, Size, StackVariant, bar_chart, data_table, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`VoltageProfile`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VoltageProfileProps {
    /// The buses.
    #[prop(default)]
    pub buses: Prop<Vec<SharedString>>,
    /// Each bus's voltage, per unit.
    #[prop(default)]
    pub values: Prop<Vec<f64>>,
    /// An outline or striped table.
    #[prop(default)]
    pub variant: Prop<VoltageProfileVariant>,
}

/// The looks of [`VoltageProfile`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VoltageProfileVariant {
    /// An outline table.
    #[default]
    Outline,
    /// A striped table.
    Striped,
}

/// bus voltages in per unit: a bar for each bus, and a table of the buses outside the band.
#[component]
pub fn VoltageProfile(props: VoltageProfileProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let out = move || props.buses.with(|b| b.iter().zip(props.values.get()).filter(|(_, v)| !(0.95..=1.05).contains(v))
              .map(|(n, v)| vec![n.clone(), SharedString::from(format!("{v:.3}")), SharedString::from(if v < 0.95 { copy::VP_LOW() } else { copy::VP_HIGH() })]).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    bar_chart().label(copy::VP_TITLE()).series(split(copy::VP_SERIES())).values(Prop::bind(move || vec![props.values.get()])).categories(props.buses).unit(copy::VP_PU()).variant(BarChartVariant::Grouped)
                )
                .child(
                    data_table().label(copy::VP_OUT()).columns(split(copy::VP_COLUMNS())).rows(Prop::bind(out)).empty(copy::VP_NONE()).sort(copy::VP_SORT()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { VoltageProfileVariant::Outline => DataTableVariant::Outline, VoltageProfileVariant::Striped => DataTableVariant::Striped }))
                )
        })
    })
}
