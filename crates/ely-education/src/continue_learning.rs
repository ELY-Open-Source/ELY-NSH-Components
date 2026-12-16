//! 0937 ContinueLearning: where the learner left off: the lesson's frame with its length, the course it belongs to, how much of it is watched, and a key that picks up from there. (compose 06b0671c)

use ely_nsh_base::{ButtonVariant, PanelVariant, ProgressBarVariant, Size, StackVariant, TextVariant, ThumbnailVariant, button, panel, progress_bar, stack, text, thumbnail};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ContinueLearning`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ContinueLearningProps {
    /// The course.
    #[prop(default)]
    pub course: Prop<SharedString>,
    /// The lesson left off.
    #[prop(default)]
    pub lesson: Prop<SharedString>,
    /// The lesson's frame.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The lesson's length.
    #[prop(default)]
    pub length: Prop<SharedString>,
    /// How much is watched, 0 to 100.
    #[prop(default)]
    pub watched: Prop<f64>,
    /// Ruled or ink panel.
    #[prop(default)]
    pub variant: Prop<ContinueLearningVariant>,
}

/// The looks of [`ContinueLearning`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ContinueLearningVariant {
    /// A ruled panel.
    #[default]
    Ruled,
    /// An ink panel.
    Ink,
}

/// What a [`ContinueLearning`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ContinueLearningEvent {
    /// Picking up was asked for.
    Resume,
}

/// where the learner left off: the lesson's frame with its length, the course it belongs to, how much of it is watched, and a key that picks up from there.
#[component]
pub fn ContinueLearning(props: ContinueLearningProps, cx: Scope<ContinueLearningEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            panel().title(copy::CL_TITLE()).meta(props.course)
                .variant(Prop::bind(move || match props.variant.get() { ContinueLearningVariant::Ruled => PanelVariant::Ruled, ContinueLearningVariant::Ink => PanelVariant::Ink }))
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            thumbnail().src(props.src).label(props.lesson).duration(props.length).announce(copy::CL_THUMB()).variant(ThumbnailVariant::Film).on_press(move || cx.emit(ContinueLearningEvent::Resume))
                        )
                        .child(
                            stack().variant(StackVariant::Column)
                                .child(
                                    text().text(props.lesson).variant(TextVariant::Body)
                                )
                                .child(
                                    progress_bar().label(copy::CL_WATCHED()).value(props.watched).format(copy::CL_FORMAT()).variant(ProgressBarVariant::Fill).size(Size::Small)
                                )
                                .child(
                                    button().label(copy::CL_RESUME()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(ContinueLearningEvent::Resume))
                                )
                        )
                )
        })
    })
}
