//! 2640 ComplianceReport: an AI compliance report: the share of controls passed on a ring, the controls passed, failed and in review, each control with its framework, status and evidence, and a key to export. (compose 20975926)

use ely_nsh_base::{ButtonVariant, DataTableVariant, KpiStripVariant, ProgressRingVariant, Size, StackVariant, button, data_table, kpi_strip, progress_ring, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ComplianceReport`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ComplianceReportProps {
    /// Each control: control, framework, status, evidence.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Controls passed, failed and in review.
    #[prop(default)]
    pub figures: Prop<Vec<SharedString>>,
    /// The share passed, 0 to 100.
    #[prop(default)]
    pub score: Prop<f64>,
    /// Ticks or segments.
    #[prop(default)]
    pub variant: Prop<ComplianceReportVariant>,
}

/// The looks of [`ComplianceReport`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ComplianceReportVariant {
    /// Ticks.
    #[default]
    Ticks,
    /// Segments.
    Segments,
}

/// What a [`ComplianceReport`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ComplianceReportEvent {
    /// Export was pressed.
    Export,
    /// A control was opened.
    #[args(control)]
    Open(u32),
}

/// an AI compliance report: the share of controls passed on a ring, the controls passed, failed and in review, each control with its framework, status and evidence, and a key to export.
#[component]
pub fn ComplianceReport(props: ComplianceReportProps, cx: Scope<ComplianceReportEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            progress_ring().label(copy::CM_PASSED()).value(props.score).format(copy::CM_PERCENT())
                                .variant(Prop::bind(move || match props.variant.get() { ComplianceReportVariant::Ticks => ProgressRingVariant::Ticks, ComplianceReportVariant::Segments => ProgressRingVariant::Segments }))
                        )
                        .child(
                            kpi_strip().label(copy::CM_TOTALS()).items(split(copy::CM_TERMS())).values(props.figures).variant(KpiStripVariant::Ink)
                        )
                )
                .child(
                    data_table().label(copy::CM_TITLE()).columns(split(copy::CM_COLUMNS())).rows(props.rows).empty(copy::CM_EMPTY()).sort(copy::CM_SORT()).variant(DataTableVariant::Outline).size(Size::Small)
                        .on_select(move |i: &u32| cx.emit(ComplianceReportEvent::Open(*i)))
                )
                .child(
                    button().label(copy::CM_EXPORT()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(ComplianceReportEvent::Export))
                )
        })
    })
}
