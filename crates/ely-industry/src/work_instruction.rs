//! 2230 WorkInstruction: work instructions at the station: the steps with the current one, the picture for this step, and a key to confirm it and go on. (compose 0b56c0d9)

use ely_nsh_base::{ButtonVariant, ImageVariant, StackVariant, StepsNavVariant, button, image, stack, steps_nav};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WorkInstruction`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WorkInstructionProps {
    /// Each step.
    #[prop(default)]
    pub steps: Prop<Vec<SharedString>>,
    /// What to do in each.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// Each step's picture.
    #[prop(default)]
    pub pictures: Prop<Vec<SharedString>>,
    /// A column or a row.
    #[prop(default)]
    pub variant: Prop<WorkInstructionVariant>,
}

/// The looks of [`WorkInstruction`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WorkInstructionVariant {
    /// A column.
    #[default]
    Column,
    /// A row.
    Row,
}

/// What a [`WorkInstruction`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WorkInstructionEvent {
    /// The step changed.
    #[args(step)]
    Step(u32),
    /// The last step was confirmed.
    Done,
}

/// work instructions at the station: the steps with the current one, the picture for this step, and a key to confirm it and go on.
#[component]
pub fn WorkInstruction(props: WorkInstructionProps, cx: Scope<WorkInstructionEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    steps_nav().label(copy::WI_TITLE()).steps(props.steps).descriptions(props.details).current(Prop::bind(move || at.get())).step(copy::WI_STEP()).done(copy::WI_DONE())
                        .variant(Prop::bind(move || match props.variant.get() { WorkInstructionVariant::Column => StepsNavVariant::Column, WorkInstructionVariant::Row => StepsNavVariant::Row }))
                        .on_change(move |i: &u32| { at.set(*i); cx.emit(WorkInstructionEvent::Step(*i)) })
                )
                .child(
                    image().src(Prop::bind(move || props.pictures.with(|p| p.get(at.get() as usize).cloned().unwrap_or_default()))).alt(Prop::bind(move || props.steps.with(|s| s.get(at.get() as usize).cloned().unwrap_or_default())))
                        .fallback(copy::WI_NO_PICTURE()).ratio(1.6).variant(ImageVariant::Plate)
                )
                .child(
                    button().label(copy::WI_CONFIRM()).variant(ButtonVariant::Primary)
                        .on_press(move || { let n = props.steps.with(|s| s.len()) as u32; if at.get_untracked() + 1 >= n { cx.emit(WorkInstructionEvent::Done) } else { at.update(|a| *a += 1); cx.emit(WorkInstructionEvent::Step(at.get_untracked())) } })
                )
        })
    })
}
