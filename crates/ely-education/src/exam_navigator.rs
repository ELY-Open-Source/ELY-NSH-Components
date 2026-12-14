//! 0979 ExamNavigator: every question in a test as numbered cells: answered, flagged and open counted on a strip, the current one marked, a flag key for it, and previous and next keys. (compose 0ca0a536)

use ely_nsh_base::{KpiStripVariant, PaginationVariant, Size, StackVariant, ToggleChipVariant, kpi_strip, pagination, stack, toggle_chip};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ExamNavigator`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ExamNavigatorProps {
    /// How many questions there are.
    #[prop(default)]
    pub total: Prop<u32>,
    /// The questions answered.
    #[prop(default)]
    pub answered: Prop<Vec<u32>>,
    /// The questions flagged for review.
    #[prop(default)]
    pub flagged: Prop<Vec<u32>>,
    /// The question open now.
    #[prop(default)]
    pub current: Prop<u32>,
    /// Cells or compact paging.
    #[prop(default)]
    pub variant: Prop<ExamNavigatorVariant>,
}

/// The looks of [`ExamNavigator`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ExamNavigatorVariant {
    /// Numbered cells.
    #[default]
    Cells,
    /// Compact paging.
    Compact,
}

/// What a [`ExamNavigator`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ExamNavigatorEvent {
    /// Another question was opened.
    #[args(question)]
    Go(u32),
    /// A question was flagged or unflagged.
    #[args(question, flagged)]
    Flag(u32, bool),
}

/// every question in a test as numbered cells: answered, flagged and open counted on a strip, the current one marked, a flag key for it, and previous and next keys.
#[component]
pub fn ExamNavigator(props: ExamNavigatorProps, cx: Scope<ExamNavigatorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = signal(0u32);
            let flags = signal(Vec::<u32>::new());
            effect(move || at.set(props.current.get()));
            effect(move || flags.set(props.flagged.get()));
            let go = move |i: u32| { at.set(i); cx.emit(ExamNavigatorEvent::Go(i)) };
            let tally = move || { let a = props.answered.with(|a| a.len()); let f = flags.with(|f| f.len()); vec![a.to_string().into(), f.to_string().into(), (props.total.get() as usize).saturating_sub(a).to_string().into()] };
            stack().variant(StackVariant::Column)
                .child(
                    kpi_strip().label(copy::EN_TALLY()).items(split(copy::EN_COUNTS())).values(Prop::bind(tally)).variant(KpiStripVariant::Ink)
                )
                .child(
                    pagination().page(Prop::bind(move || at.get() + 1)).total(props.total).label(copy::EN_LABEL()).previous(copy::EN_PREVIOUS()).next(copy::EN_NEXT()).page_label(copy::EN_QUESTION()).ellipsis(copy::EN_ELLIPSIS())
                        .variant(Prop::bind(move || match props.variant.get() { ExamNavigatorVariant::Cells => PaginationVariant::Cells, ExamNavigatorVariant::Compact => PaginationVariant::Compact }))
                        .on_change(move |p: &u32| go(p.saturating_sub(1)))
                )
                .child(
                    toggle_chip().label(copy::EN_FLAG()).pressed(Prop::bind(move || flags.with(|f| f.contains(&at.get())))).variant(ToggleChipVariant::Accent).size(Size::Small)
                        .on_change(move |v: &bool| { let i = at.get(); flags.update(|f| { f.retain(|x| *x != i); if *v { f.push(i) } }); cx.emit(ExamNavigatorEvent::Flag(i, *v)) })
                )
        })
    })
}
