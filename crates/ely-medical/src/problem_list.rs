//! 0857 ProblemList: a patient's problem list: each problem with its code, onset and status, shown active, resolved or all, and a key to add one. (compose 3d84b62d)

use ely_nsh_base::{ButtonVariant, DataTableVariant, PanelVariant, Size, StackVariant, button, data_table, panel, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ProblemList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ProblemListProps {
    /// Each problem: name, code, onset, status.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// The indexes of resolved problems.
    #[prop(default)]
    pub resolved: Prop<Vec<u32>>,
    /// Outline or striped rows.
    #[prop(default)]
    pub variant: Prop<ProblemListVariant>,
}

/// The looks of [`ProblemList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ProblemListVariant {
    /// Outlined rows.
    #[default]
    Outline,
    /// Striped rows.
    Striped,
}

/// What a [`ProblemList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ProblemListEvent {
    /// A problem was opened, by index in the full list.
    #[args(problem)]
    Open(u32),
    /// Adding a problem was asked for.
    Add,
}

/// a patient's problem list: each problem with its code, onset and status, shown active, resolved or all, and a key to add one.
#[component]
pub fn ProblemList(props: ProblemListProps, cx: Scope<ProblemListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let show = signal(0u32);
            let keep = move || props.rows.with(|r| (0..r.len()).filter(|i| { let done = props.resolved.with(|d| d.contains(&(*i as u32))); match show.get() { 0 => !done, 1 => done, _ => true } }).collect::<Vec<_>>());
            panel().title(copy::PL_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            segmented_control().label(copy::PL_SHOW()).items(split(copy::PL_SHOWS())).value(Prop::bind(move || show.get())).on_change(move |i: &u32| show.set(*i)).size(Size::Small)
                        )
                        .child(
                            button().label(copy::PL_ADD()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(ProblemListEvent::Add))
                        )
                )
                .child(
                    data_table().label(copy::PL_LABEL()).columns(split(copy::PL_COLUMNS())).empty(copy::PL_EMPTY())
                        .rows(Prop::bind(move || { let k = keep(); props.rows.with(|r| k.iter().map(|i| r[*i].clone()).collect::<Vec<_>>()) }))
                        .variant(Prop::bind(move || match props.variant.get() { ProblemListVariant::Outline => DataTableVariant::Outline, ProblemListVariant::Striped => DataTableVariant::Striped }))
                        .on_select(move |i: &u32| { if let Some(at) = keep().get(*i as usize) { cx.emit(ProblemListEvent::Open(*at as u32)) } })
                )
        })
    })
}
