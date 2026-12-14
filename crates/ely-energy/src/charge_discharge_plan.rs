//! 2343 ChargeDischargePlan: the charge and discharge plan: the power planned each hour in bars, and a table to edit it, charge below zero. (compose df1b3680)

use ely_nsh_base::{BarChartVariant, EditableTableEvent, EditableTableVariant, StackVariant, bar_chart, editable_table, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ChargeDischargePlan`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ChargeDischargePlanProps {
    /// The hours.
    #[prop(default)]
    pub hours: Prop<Vec<SharedString>>,
    /// The power planned each hour, in kW; charging below zero.
    #[prop(default)]
    pub power: Prop<Vec<f64>>,
    /// A grid or a sheet.
    #[prop(default)]
    pub variant: Prop<ChargeDischargePlanVariant>,
}

/// The looks of [`ChargeDischargePlan`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ChargeDischargePlanVariant {
    /// A grid.
    #[default]
    Grid,
    /// A sheet.
    Sheet,
}

/// What a [`ChargeDischargePlan`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ChargeDischargePlanEvent {
    /// An hour's power was edited.
    #[args(hour, power)]
    Plan(u32, f64),
}

/// the charge and discharge plan: the power planned each hour in bars, and a table to edit it, charge below zero.
#[component]
pub fn ChargeDischargePlan(props: ChargeDischargePlanProps, cx: Scope<ChargeDischargePlanEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let plan = signal(props.power.get_untracked());
            effect(move || plan.set(props.power.get()));
            let rows = move || props.hours.with(|h| h.iter().enumerate().map(|(i, x)| vec![x.clone(), SharedString::from(format!("{:.0}", plan.with(|p| p.get(i).copied().unwrap_or(0.0))))]).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    bar_chart().label(copy::CP_TITLE()).series(split(copy::CP_SERIES())).values(Prop::bind(move || vec![plan.get()])).categories(props.hours).unit(copy::CP_KW()).variant(BarChartVariant::Grouped)
                )
                .child(
                    editable_table().label(copy::CP_TABLE()).columns(split(copy::CP_COLUMNS())).rows(Prop::bind(rows)).edit(copy::CP_EDIT()).invalid(copy::CP_INVALID())
                        .variant(Prop::bind(move || match props.variant.get() { ChargeDischargePlanVariant::Grid => EditableTableVariant::Grid, ChargeDischargePlanVariant::Sheet => EditableTableVariant::Sheet }))
                        .on_change(move |e: &EditableTableEvent| { let EditableTableEvent::Change(r, _, v) = e; if let Ok(x) = v.parse::<f64>() { plan.update(|p| if let Some(c) = p.get_mut(*r as usize) { *c = x }); cx.emit(ChargeDischargePlanEvent::Plan(*r, x)) } })
                )
        })
    })
}
