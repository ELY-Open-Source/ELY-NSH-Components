//! 2232 MaterialConsumption: material used against the plan: planned and used per material as paired bars, and each material's planned, used and variance in a table. (compose 247baaca)

use ely_nsh_base::{BarChartVariant, Size, StackVariant, bar_chart, data_table, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MaterialConsumption`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MaterialConsumptionProps {
    /// Each material.
    #[prop(default)]
    pub materials: Prop<Vec<SharedString>>,
    /// Each material's planned use.
    #[prop(default)]
    pub planned: Prop<Vec<f64>>,
    /// Each material's actual use.
    #[prop(default)]
    pub used: Prop<Vec<f64>>,
    /// The unit.
    #[prop(default)]
    pub unit: Prop<SharedString>,
    /// Grouped or stacked bars.
    #[prop(default)]
    pub variant: Prop<MaterialConsumptionVariant>,
}

/// The looks of [`MaterialConsumption`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MaterialConsumptionVariant {
    /// Grouped bars.
    #[default]
    Grouped,
    /// Stacked bars.
    Stacked,
}

/// material used against the plan: planned and used per material as paired bars, and each material's planned, used and variance in a table.
#[component]
pub fn MaterialConsumption(props: MaterialConsumptionProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    bar_chart().label(copy::MC_TITLE()).series(split(copy::MC_SERIES())).values(Prop::bind(move || vec![props.planned.get(), props.used.get()])).categories(props.materials).unit(props.unit)
                        .variant(Prop::bind(move || match props.variant.get() { MaterialConsumptionVariant::Grouped => BarChartVariant::Grouped, MaterialConsumptionVariant::Stacked => BarChartVariant::Stacked }))
                )
                .child(
                    data_table().label(copy::MC_TABLE()).columns(split(copy::MC_COLUMNS())).empty(copy::MC_EMPTY()).sort(copy::MC_SORT()).size(Size::Small)
                        .rows(Prop::bind(move || props.materials.with(|m| m.iter().enumerate().map(|(i, n)| { let p = props.planned.with(|v| v.get(i).copied().unwrap_or(0.0)); let u = props.used.with(|v| v.get(i).copied().unwrap_or(0.0));
                        vec![n.clone(), SharedString::from(format!("{p:.1}")), SharedString::from(format!("{u:.1}")), SharedString::from(format!("{:+.1}", u - p))] }).collect::<Vec<_>>())))
                )
        })
    })
}
