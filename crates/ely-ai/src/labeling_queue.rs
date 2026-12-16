//! 2598 LabelingQueue: labeling one item after another: how many are done of the queue, the item, the labels to pick, and keys to skip or submit. (compose 20975926)

use ely_nsh_base::{ButtonVariant, CardVariant, ProgressRingVariant, Size, StackVariant, SurveyQuestionVariant, button, card, progress_ring, stack, survey_question};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LabelingQueue`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LabelingQueueProps {
    /// The item to label.
    #[prop(default)]
    pub item: Prop<SharedString>,
    /// The labels.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// Items done.
    #[prop(default)]
    pub done: Prop<u32>,
    /// Items in the queue.
    #[prop(default)]
    pub total: Prop<u32>,
    /// One label or many.
    #[prop(default)]
    pub variant: Prop<LabelingQueueVariant>,
}

/// The looks of [`LabelingQueue`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LabelingQueueVariant {
    /// One label.
    #[default]
    Single,
    /// Many labels.
    Multi,
}

/// What a [`LabelingQueue`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LabelingQueueEvent {
    /// Labels were submitted.
    #[args(labels)]
    Submit(Vec<u32>),
    /// Skip was pressed.
    Skip,
}

/// labeling one item after another: how many are done of the queue, the item, the labels to pick, and keys to skip or submit.
#[component]
pub fn LabelingQueue(props: LabelingQueueProps, cx: Scope<LabelingQueueEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let picked = signal(Vec::<u32>::new());
            effect(move || { props.item.with(|_| ()); props.labels.with(|_| ()); picked.set(Vec::new()) });
            card().title(copy::LQ_DONE()).variant(CardVariant::Outline)
                .child(
                    progress_ring().label(copy::LQ_DONE()).format(copy::LQ_PERCENT()).variant(ProgressRingVariant::Segments).size(Size::Small)
                        .value(Prop::bind(move || { let t = props.total.get() as f64; if t <= 0.0 { 0.0 } else { props.done.get() as f64 / t * 100.0 } }))
                )
                .child(
                    survey_question().question(props.item).options(props.labels).value(Prop::bind(move || picked.get())).on_change(move |v: &Vec<u32>| picked.set(v.clone()))
                        .progress(Prop::bind(move || SharedString::from(copy::LQ_OF().replace("{n}", &(props.done.get() + 1).to_string()).replace("{total}", &props.total.get().to_string()))))
                        .variant(Prop::bind(move || match props.variant.get() { LabelingQueueVariant::Single => SurveyQuestionVariant::Single, LabelingQueueVariant::Multi => SurveyQuestionVariant::Multi }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::LQ_SKIP()).variant(ButtonVariant::Quiet).on_press(move || { picked.set(Vec::new()); cx.emit(LabelingQueueEvent::Skip) })
                        )
                        .child(
                            button().label(copy::LQ_SUBMIT()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || picked.with(|p| p.is_empty())))
                                .on_press(move || { cx.emit(LabelingQueueEvent::Submit(picked.get_untracked())); picked.set(Vec::new()) })
                        )
                )
        })
    })
}
