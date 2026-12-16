//! 0935 LessonOutline: the lessons in a module down the side: each with its length, the ones done ticked, the one in progress marked, and a ring with how much of the module is finished. (compose 06b0671c)

use ely_nsh_base::{ProgressRingVariant, Size, StackVariant, StepsNavVariant, progress_ring, stack, steps_nav};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LessonOutline`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LessonOutlineProps {
    /// The lessons.
    #[prop(default)]
    pub lessons: Prop<Vec<SharedString>>,
    /// Each lesson's kind and length.
    #[prop(default)]
    pub lengths: Prop<Vec<SharedString>>,
    /// The lesson in progress; earlier ones are done.
    #[prop(default)]
    pub current: Prop<u32>,
    /// A column or row of steps.
    #[prop(default)]
    pub variant: Prop<LessonOutlineVariant>,
}

/// The looks of [`LessonOutline`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LessonOutlineVariant {
    /// A column.
    #[default]
    Column,
    /// A row.
    Row,
}

/// What a [`LessonOutline`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LessonOutlineEvent {
    /// A lesson was opened.
    #[args(lesson)]
    Jump(u32),
}

/// the lessons in a module down the side: each with its length, the ones done ticked, the one in progress marked, and a ring with how much of the module is finished.
#[component]
pub fn LessonOutline(props: LessonOutlineProps, cx: Scope<LessonOutlineEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(0u32);
            effect(move || at.set(props.current.get()));
            let share = move || { let n = props.lessons.with(|l| l.len()).max(1) as f64; (props.current.get() as f64 / n * 100.0).min(100.0) };
            stack().variant(StackVariant::Row)
                .child(
                    progress_ring().label(copy::LO_RING()).value(Prop::bind(share)).format(copy::LO_FORMAT()).variant(ProgressRingVariant::Segments).size(Size::Small)
                )
                .child(
                    steps_nav().label(copy::LO_LABEL()).steps(props.lessons).descriptions(props.lengths).current(Prop::bind(move || at.get())).step(copy::LO_STEP()).done(copy::LO_DONE())
                        .variant(Prop::bind(move || match props.variant.get() { LessonOutlineVariant::Column => StepsNavVariant::Column, LessonOutlineVariant::Row => StepsNavVariant::Row }))
                        .on_change(move |i: &u32| { at.set(*i); cx.emit(LessonOutlineEvent::Jump(*i)) })
                )
        })
    })
}
