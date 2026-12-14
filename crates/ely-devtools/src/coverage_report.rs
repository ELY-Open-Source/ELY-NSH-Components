//! 1186 CoverageReport: how much code the tests reach: the total on a gauge, the change against the base branch, and the folders and files with their lines and coverage. (compose 849b3d11)

use ely_nsh_base::{GaugeChartVariant, Size, StackVariant, TreeTableVariant, gauge_chart, stack, stat_card, tree_table};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CoverageReport`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CoverageReportProps {
    /// Folders and files, in outline order.
    #[prop(default)]
    pub files: Prop<Vec<SharedString>>,
    /// Each entry's depth.
    #[prop(default)]
    pub depths: Prop<Vec<u32>>,
    /// Each entry's lines of code.
    #[prop(default)]
    pub lines: Prop<Vec<f64>>,
    /// Each entry's covered lines.
    #[prop(default)]
    pub covered: Prop<Vec<f64>>,
    /// The base branch's coverage in percent.
    #[prop(default)]
    pub base: Prop<f64>,
    /// An arc or a meter.
    #[prop(default)]
    pub variant: Prop<CoverageReportVariant>,
}

/// The looks of [`CoverageReport`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CoverageReportVariant {
    /// An arc.
    #[default]
    Arc,
    /// A meter.
    Meter,
}

/// What a [`CoverageReport`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CoverageReportEvent {
    /// An entry was opened: its index.
    #[args(file)]
    Open(u32),
}

/// how much code the tests reach: the total on a gauge, the change against the base branch, and the folders and files with their lines and coverage.
#[component]
pub fn CoverageReport(props: CoverageReportProps, cx: Scope<CoverageReportEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let top = move || props.depths.with(|d| d.iter().enumerate().filter(|(_, x)| **x == 0).map(|(i, _)| i).collect::<Vec<_>>());
            let total = move || props.lines.with(|l| props.covered.with(|c| { let (a, b) = top().into_iter().fold((0.0, 0.0), |(a, b), i| (a + l.get(i).copied().unwrap_or(0.0), b + c.get(i).copied().unwrap_or(0.0))); if a > 0.0 { b * 100.0 / a } else { 0.0 } }));
            let delta = move || total() - props.base.get();
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            gauge_chart().label(copy::CA_TOTAL()).value(Prop::bind(total)).max(100.0).unit(copy::CA_UNIT()).marks(split(copy::CA_MARKS())).size(Size::Small)
                                .variant(Prop::bind(move || match props.variant.get() { CoverageReportVariant::Arc => GaugeChartVariant::Arc, CoverageReportVariant::Meter => GaugeChartVariant::Meter }))
                        )
                        .child(
                            stat_card().label(copy::CA_CHANGE()).up(copy::CA_UP()).down(copy::CA_DOWN()).period(copy::CA_PERIOD()).trend(Vec::<f32>::new())
                                .value(Prop::bind(move || SharedString::from(format!("{:.1}%", total()))))
                                .delta(Prop::bind(move || SharedString::from(format!("{:+.1}%", delta()))))
                        )
                )
                .child(
                    tree_table().label(copy::CA_LABEL()).columns(split(copy::CA_COLUMNS())).depths(props.depths).variant(TreeTableVariant::Outline)
                        .rows(Prop::bind(move || props.files.with(|f| props.lines.with(|l| props.covered.with(|c| f.iter().enumerate().map(|(i, n)| { let a = l.get(i).copied().unwrap_or(0.0); let b = c.get(i).copied().unwrap_or(0.0);
                        vec![n.clone(), SharedString::from(format!("{a:.0}")), SharedString::from(format!("{:.1}%", if a > 0.0 { b * 100.0 / a } else { 0.0 }))] }).collect::<Vec<_>>())))))
                        .on_select(move |i: &u32| cx.emit(CoverageReportEvent::Open(*i)))
                )
        })
    })
}
