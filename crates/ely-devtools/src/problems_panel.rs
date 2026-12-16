//! 1257 ProblemsPanel: the problems in a workspace: counts of errors, warnings and notes, a switch to show one level, and the problems under sticky file bands with their line. (compose 82517136)

use ely_nsh_base::{KpiStripVariant, Size, StackVariant, StickyHeaderVariant, kpi_strip, segmented_control, stack, sticky_header};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ProblemsPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ProblemsPanelProps {
    /// The files with problems.
    #[prop(default)]
    pub files: Prop<Vec<SharedString>>,
    /// Each problem's file.
    #[prop(default)]
    pub owners: Prop<Vec<u32>>,
    /// Each problem: 0 error, 1 warning, 2 note.
    #[prop(default)]
    pub levels: Prop<Vec<u32>>,
    /// Each problem's message.
    #[prop(default)]
    pub messages: Prop<Vec<SharedString>>,
    /// Each problem's line.
    #[prop(default)]
    pub lines: Prop<Vec<u32>>,
    /// Bands or rules.
    #[prop(default)]
    pub variant: Prop<ProblemsPanelVariant>,
}

/// The looks of [`ProblemsPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ProblemsPanelVariant {
    /// Bands.
    #[default]
    Band,
    /// Rules.
    Rule,
}

/// What a [`ProblemsPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ProblemsPanelEvent {
    /// A problem was opened.
    #[args(problem)]
    Open(u32),
}

/// the problems in a workspace: counts of errors, warnings and notes, a switch to show one level, and the problems under sticky file bands with their line.
#[component]
pub fn ProblemsPanel(props: ProblemsPanelProps, cx: Scope<ProblemsPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let level = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let keep = move || props.levels.with(|v| props.owners.with(|o| { let mut k = (0..v.len()).filter(|i| level.get() == 0 || v[*i] == level.get() - 1).collect::<Vec<_>>(); k.sort_by_key(|i| o.get(*i).copied().unwrap_or(0)); k }));
            stack().variant(StackVariant::Column)
                .child(
                    kpi_strip().label(copy::PB_COUNTS()).items(split(copy::PB_COUNT_NAMES())).variant(KpiStripVariant::Strip)
                        .values(Prop::bind(move || props.levels.with(|v| (0..3).map(|k| SharedString::from(v.iter().filter(|x| **x == k).count().to_string())).collect::<Vec<_>>())))
                )
                .child(
                    segmented_control().label(copy::PB_SHOW()).items(split(copy::PB_LEVELS())).value(Prop::bind(move || level.get())).size(Size::Small).on_change(move |i: &u32| level.set(*i))
                )
                .child(
                    sticky_header().label(copy::PB_LABEL()).sections(props.files)
                        .counts(Prop::bind(move || props.files.with(|f| props.owners.with(|o| (0..f.len() as u32).map(|g| keep().into_iter().filter(|i| o.get(*i).copied().unwrap_or(0) == g).count() as u32).collect::<Vec<_>>()))))
                        .rows(Prop::bind(move || props.messages.with(|m| props.lines.with(|l| keep().into_iter().map(|i| SharedString::from(copy::PB_LINE().replace("{line}", &l.get(i).copied().unwrap_or(0).to_string()).replace("{message}", &m[i]))).collect::<Vec<_>>()))))
                        .variant(Prop::bind(move || match props.variant.get() { ProblemsPanelVariant::Band => StickyHeaderVariant::Band, ProblemsPanelVariant::Rule => StickyHeaderVariant::Rule }))
                        .on_select(move |i: &u32| { if let Some(x) = keep().get(*i as usize) { cx.emit(ProblemsPanelEvent::Open(*x as u32)) } })
                )
        })
    })
}
