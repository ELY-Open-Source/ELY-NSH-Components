//! 2519 JobBoardGov: the public job board: the sectors to show as chips, the matching jobs with employer, district and pay, and an apply key for the chosen job. (compose 5fb7f096)

use ely_nsh_base::{ButtonVariant, ChipSelectVariant, DataTableVariant, Size, StackVariant, button, chip_select, data_table, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`JobBoardGov`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct JobBoardGovProps {
    /// The sectors.
    #[prop(default)]
    pub sectors: Prop<Vec<SharedString>>,
    /// Each job: title, employer, district, pay.
    #[prop(default)]
    pub jobs: Prop<Vec<Vec<SharedString>>>,
    /// Each job's sector.
    #[prop(default)]
    pub groups: Prop<Vec<u32>>,
    /// Outline or striped rows.
    #[prop(default)]
    pub variant: Prop<JobBoardGovVariant>,
}

/// The looks of [`JobBoardGov`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum JobBoardGovVariant {
    /// Outline rows.
    #[default]
    Outline,
    /// Striped rows.
    Striped,
}

/// What a [`JobBoardGov`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum JobBoardGovEvent {
    /// Apply was pressed.
    #[args(job)]
    Apply(u32),
}

/// the public job board: the sectors to show as chips, the matching jobs with employer, district and pay, and an apply key for the chosen job.
#[component]
pub fn JobBoardGov(props: JobBoardGovProps, cx: Scope<JobBoardGovEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let shown_sectors = signal(props.sectors.get_untracked());
            effect(move || shown_sectors.set(props.sectors.get()));
            let at = signal(Option::<u32>::None);
            let shown = move || props.groups.with(|g| g.iter().enumerate().filter(|(_, s)| props.sectors.with(|n| n.get(**s as usize).is_some_and(|x| shown_sectors.with(|v| v.contains(x))))).map(|(i, _)| i).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    chip_select().label(copy::JB_SECTORS()).items(props.sectors).value(Prop::bind(move || shown_sectors.get())).variant(ChipSelectVariant::Outline).size(Size::Small)
                        .on_change(move |v: &Vec<String>| { shown_sectors.set(v.iter().map(|x| SharedString::from(x.clone())).collect()); at.set(None) })
                )
                .child(
                    data_table().label(copy::JB_JOBS()).columns(split(copy::JB_COLUMNS())).rows(Prop::bind(move || shown().into_iter().map(|i| props.jobs.with(|j| j.get(i).cloned().unwrap_or_default())).collect::<Vec<_>>())).empty(copy::JB_NONE()).sort(copy::JB_SORT())
                        .variant(Prop::bind(move || match props.variant.get() { JobBoardGovVariant::Outline => DataTableVariant::Outline, JobBoardGovVariant::Striped => DataTableVariant::Striped }))
                        .on_select(move |i: &u32| at.set(shown().get(*i as usize).map(|n| *n as u32)))
                )
                .child(
                    button().label(copy::JB_APPLY()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || at.get().is_none()))
                        .on_press(move || if let Some(n) = at.get() { cx.emit(JobBoardGovEvent::Apply(n)) })
                )
        })
    })
}
