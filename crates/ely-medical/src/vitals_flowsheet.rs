//! 0858 VitalsFlowsheet: a vitals flowsheet: each vital in a row against the charting times in columns, and the row picked drawn as a trend under the sheet. (compose 3d84b62d)

use ely_nsh_base::{DataTableVariant, StackVariant, data_table, line_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`VitalsFlowsheet`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VitalsFlowsheetProps {
    /// The vitals, one row each.
    #[prop(default)]
    pub vitals: Prop<Vec<SharedString>>,
    /// Each vital's unit.
    #[prop(default)]
    pub units: Prop<Vec<SharedString>>,
    /// The charting times.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// Each vital's readings, one per time.
    #[prop(default)]
    pub values: Prop<Vec<Vec<f64>>>,
    /// Ledger or striped rows.
    #[prop(default)]
    pub variant: Prop<VitalsFlowsheetVariant>,
}

/// The looks of [`VitalsFlowsheet`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VitalsFlowsheetVariant {
    /// Ledger rows.
    #[default]
    Ledger,
    /// Striped rows.
    Striped,
}

/// a vitals flowsheet: each vital in a row against the charting times in columns, and the row picked drawn as a trend under the sheet.
#[component]
pub fn VitalsFlowsheet(props: VitalsFlowsheetProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let row = signal(0usize);
            let fmt = |x: f64| if x.fract() == 0.0 { format!("{x:.0}") } else { format!("{x:.1}") };
            stack().variant(StackVariant::Column)
                .child(
                    data_table().label(copy::VF_LABEL()).empty(copy::VF_EMPTY())
                        .columns(Prop::bind(move || { let mut c = vec![SharedString::from(copy::VF_VITAL())]; c.extend(props.times.get()); c }))
                        .rows(Prop::bind(move || props.vitals.with(|v| props.values.with(|x| v.iter().enumerate().map(|(i, name)| { let mut r = vec![name.clone()]; r.extend(x.get(i).map(|row| row.iter().map(|y| SharedString::from(fmt(*y))).collect::<Vec<_>>()).unwrap_or_default()); r }).collect::<Vec<_>>()))))
                        .variant(Prop::bind(move || match props.variant.get() { VitalsFlowsheetVariant::Ledger => DataTableVariant::Ledger, VitalsFlowsheetVariant::Striped => DataTableVariant::Striped }))
                        .on_select(move |i: &u32| row.set(*i as usize))
                )
                .child(
                    line_chart().label(Prop::bind(move || props.vitals.with(|v| v.get(row.get()).cloned().unwrap_or_default()))).ticks(props.times)
                        .series(Prop::bind(move || props.vitals.with(|v| v.get(row.get()).cloned().into_iter().collect::<Vec<_>>())))
                        .values(Prop::bind(move || props.values.with(|x| x.get(row.get()).cloned().into_iter().collect::<Vec<_>>())))
                        .unit(Prop::bind(move || props.units.with(|u| u.get(row.get()).cloned().unwrap_or_default())))
                )
        })
    })
}
