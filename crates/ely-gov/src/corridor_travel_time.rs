//! 2487 CorridorTravelTime: travel times on the main corridors: each corridor's time now, usual time and delay, and the spread of today's times. (compose 13cd6e1b)

use ely_nsh_base::{BoxPlotVariant, DataTableVariant, StackVariant, box_plot, data_table, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CorridorTravelTime`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CorridorTravelTimeProps {
    /// The corridors.
    #[prop(default)]
    pub corridors: Prop<Vec<SharedString>>,
    /// The time now, in minutes.
    #[prop(default)]
    pub now: Prop<Vec<f64>>,
    /// The usual time, in minutes.
    #[prop(default)]
    pub usual: Prop<Vec<f64>>,
    /// Today's measured times on each corridor.
    #[prop(default)]
    pub samples: Prop<Vec<Vec<f64>>>,
    /// Boxes or points.
    #[prop(default)]
    pub variant: Prop<CorridorTravelTimeVariant>,
}

/// The looks of [`CorridorTravelTime`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CorridorTravelTimeVariant {
    /// Boxes.
    #[default]
    Box,
    /// Points.
    Points,
}

/// What a [`CorridorTravelTime`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CorridorTravelTimeEvent {
    /// A corridor was chosen.
    #[args(corridor)]
    Select(u32),
}

/// travel times on the main corridors: each corridor's time now, usual time and delay, and the spread of today's times.
#[component]
pub fn CorridorTravelTime(props: CorridorTravelTimeProps, cx: Scope<CorridorTravelTimeEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let num = |v: &Vec<f64>, i: usize| v.get(i).copied().unwrap_or(0.0);
            let rows = move || props.corridors.with(|c| (0..c.len()).map(|i| { let n = props.now.with(|v| num(v, i)); let u = props.usual.with(|v| num(v, i)); vec![c[i].clone(), SharedString::from(format!("{n:.0}")), SharedString::from(format!("{u:.0}")), SharedString::from(format!("{:+.0}", n - u))] }).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    data_table().label(copy::CT_TABLE()).columns(split(copy::CT_COLUMNS())).rows(Prop::bind(rows)).empty(copy::CT_NONE()).sort(copy::CT_SORT()).variant(DataTableVariant::Striped)
                        .on_select(move |i: &u32| cx.emit(CorridorTravelTimeEvent::Select(*i)))
                )
                .child(
                    box_plot().label(copy::CT_SPREAD()).groups(props.corridors).values(props.samples).unit(copy::CT_UNIT())
                        .variant(Prop::bind(move || match props.variant.get() { CorridorTravelTimeVariant::Box => BoxPlotVariant::Box, CorridorTravelTimeVariant::Points => BoxPlotVariant::Points }))
                )
        })
    })
}
