//! 0403 EquityCurve: account equity over time against its high-water mark, the period picked on a segmented switch and the return on a readout. (compose b5d59089)

use ely_nsh_base::{LineChartVariant, NumberDisplayVariant, PanelVariant, Size, StackVariant, line_chart, number_display, panel, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EquityCurve`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EquityCurveProps {
    /// Equity through the period.
    #[prop(default)]
    pub equity: Prop<Vec<f64>>,
    /// Date labels.
    #[prop(default)]
    pub ticks: Prop<Vec<SharedString>>,
    /// The period: 1M, 3M, 1Y or all.
    #[prop(default)]
    pub value: Prop<u32>,
    /// Area or line.
    #[prop(default)]
    pub variant: Prop<EquityCurveVariant>,
}

/// The looks of [`EquityCurve`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EquityCurveVariant {
    /// The equity filled.
    #[default]
    Area,
    /// Lines.
    Line,
}

/// What a [`EquityCurve`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EquityCurveEvent {
    /// Another period was chosen.
    #[args(index)]
    Period(u32),
}

/// account equity over time against its high-water mark, the period picked on a segmented switch and the return on a readout.
#[component]
pub fn EquityCurve(props: EquityCurveProps, cx: Scope<EquityCurveEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let period = signal(0u32);
            effect(move || period.set(props.value.get()));
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let peak = move || props.equity.with(|e| e.iter().scan(f64::MIN, |m, v| { *m = m.max(*v); Some(*m) }).collect::<Vec<_>>());
            let ret = move || props.equity.with(|e| match (e.first(), e.last()) { (Some(a), Some(b)) if *a != 0.0 => 100.0 * (b - a) / a, _ => 0.0 });
            panel().title(copy::EC_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            number_display().label(copy::EC_RETURN()).value(Prop::bind(ret)).decimals(2u32).unit(copy::EC_PERCENT()).variant(NumberDisplayVariant::Delta)
                        )
                        .child(
                            segmented_control().label(copy::EC_PERIOD()).items(split(copy::EC_PERIODS())).value(Prop::bind(move || period.get())).size(Size::Small)
                                .on_change(move |i: &u32| { period.set(*i); cx.emit(EquityCurveEvent::Period(*i)); })
                        )
                )
                .child(
                    line_chart().label(copy::EC_TITLE()).series(split(copy::EC_SERIES())).ticks(props.ticks).unit(copy::EC_UNIT())
                        .values(Prop::bind(move || vec![props.equity.get(), peak()]))
                        .variant(Prop::bind(move || match props.variant.get() { EquityCurveVariant::Area => LineChartVariant::Area, EquityCurveVariant::Line => LineChartVariant::Line }))
                )
        })
    })
}
