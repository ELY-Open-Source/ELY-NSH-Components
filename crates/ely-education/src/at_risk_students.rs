//! 1034 AtRiskStudents: students who may fall behind: a filter by risk level, a table of each with their risk score and why, and a key to alert the student's advisor about the one chosen. (compose 06b0671c)

use ely_nsh_base::{ButtonVariant, DataTableVariant, SegmentedNavVariant, Size, StackVariant, button, data_table, segmented_nav, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AtRiskStudents`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AtRiskStudentsProps {
    /// Each student: name, risk score, reason.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Each student's level: 0 high, 1 medium, 2 watch.
    #[prop(default)]
    pub levels: Prop<Vec<u32>>,
    /// Outline, striped or ledger table.
    #[prop(default)]
    pub variant: Prop<AtRiskStudentsVariant>,
}

/// The looks of [`AtRiskStudents`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AtRiskStudentsVariant {
    /// Outlined.
    #[default]
    Outline,
    /// Striped.
    Striped,
    /// A ledger.
    Ledger,
}

/// What a [`AtRiskStudents`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AtRiskStudentsEvent {
    /// The advisor was alerted, by index in the full list.
    #[args(student)]
    Notify(u32),
}

/// students who may fall behind: a filter by risk level, a table of each with their risk score and why, and a key to alert the student's advisor about the one chosen.
#[component]
pub fn AtRiskStudents(props: AtRiskStudentsProps, cx: Scope<AtRiskStudentsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let level = signal(0u32);
            let at = signal(None::<usize>);
            let keep = move || props.levels.with(|l| (0..l.len()).filter(|i| l[*i] == level.get()).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    segmented_nav().label(copy::AR2_LEVEL()).items(split(copy::AR2_LEVELS())).current(Prop::bind(move || level.get())).variant(SegmentedNavVariant::Open).size(Size::Small)
                        .counts(Prop::bind(move || props.levels.with(|l| (0..3u32).map(|k| SharedString::from(l.iter().filter(|x| **x == k).count().to_string())).collect::<Vec<_>>())))
                        .on_change(move |i: &u32| { level.set(*i); at.set(None) })
                )
                .child(
                    data_table().label(copy::AR2_LABEL()).columns(split(copy::AR2_COLUMNS())).empty(copy::AR2_EMPTY()).sort(copy::AR2_SORT())
                        .rows(Prop::bind(move || { let k = keep(); props.rows.with(|r| k.iter().filter_map(|i| r.get(*i).cloned()).collect::<Vec<_>>()) }))
                        .variant(Prop::bind(move || match props.variant.get() { AtRiskStudentsVariant::Outline => DataTableVariant::Outline, AtRiskStudentsVariant::Striped => DataTableVariant::Striped, AtRiskStudentsVariant::Ledger => DataTableVariant::Ledger }))
                        .on_select(move |i: &u32| at.set(keep().get(*i as usize).copied()))
                )
                .child(
                    button().label(copy::AR2_NOTIFY()).variant(ButtonVariant::Primary).size(Size::Small).disabled(Prop::bind(move || at.get().is_none()))
                        .on_press(move || { if let Some(i) = at.get() { cx.emit(AtRiskStudentsEvent::Notify(i as u32)) } })
                )
        })
    })
}
