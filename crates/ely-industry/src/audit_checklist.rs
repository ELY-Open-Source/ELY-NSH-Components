//! 2256 AuditChecklist: an audit to run: each clause with a finding to mark — conforms, minor, major or not applicable — and how far through the audit is. (compose 247baaca)

use ely_nsh_base::{ProgressBarVariant, SegmentedControlVariant, Size, StackVariant, progress_bar, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AuditChecklist`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AuditChecklistProps {
    /// Each clause.
    #[prop(default)]
    pub clauses: Prop<Vec<SharedString>>,
    /// Outline or solid marks.
    #[prop(default)]
    pub variant: Prop<AuditChecklistVariant>,
}

/// The looks of [`AuditChecklist`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AuditChecklistVariant {
    /// Outline marks.
    #[default]
    Outline,
    /// Solid marks.
    Solid,
}

/// What a [`AuditChecklist`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AuditChecklistEvent {
    /// A clause was marked.
    #[args(clause, finding)]
    Mark(u32, u32),
}

/// an audit to run: each clause with a finding to mark — conforms, minor, major or not applicable — and how far through the audit is.
#[component]
pub fn AuditChecklist(props: AuditChecklistProps, cx: Scope<AuditChecklistEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let marks = signal(Vec::<u32>::new());
            stack().variant(StackVariant::Column)
                .child(
                    progress_bar().label(copy::AU_PROGRESS()).format(copy::AU_PERCENT()).variant(ProgressBarVariant::Cells)
                        .value(Prop::bind(move || { let n = props.clauses.with(|c| c.len()); if n == 0 { 0.0 } else { marks.with(|m| m.len()) as f64 / n as f64 * 100.0 } }))
                )
                .child(
                    dynamic(move || stack().variant(StackVariant::Column).children(props.clauses.get().into_iter().enumerate().map(move |(i, c)| { let k = i as u32;
                        segmented_control().label(c).items(split(copy::AU_FINDINGS())).size(Size::Small).value(Prop::bind(move || marks.with(|m| m.get(i).copied().unwrap_or(u32::MAX))))
                        .variant(match props.variant.get() { AuditChecklistVariant::Outline => SegmentedControlVariant::Outline, AuditChecklistVariant::Solid => SegmentedControlVariant::Solid })
                        .on_change(move |f: &u32| { marks.update(|m| { if m.len() <= i { m.resize(i + 1, u32::MAX) } m[i] = *f }); cx.emit(AuditChecklistEvent::Mark(k, *f)) }).into_element() }).collect::<Vec<_>>()))
                )
        })
    })
}
