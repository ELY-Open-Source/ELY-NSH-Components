//! 2279 SafetyTraining: safety training for a person: each course with how far through and when it is due, how many are overdue, and a course to start. (compose 0b56c0d9)

use ely_nsh_base::{BadgeVariant, ButtonVariant, CaptionVariant, HeadingVariant, ProgressBarVariant, Size, StackVariant, badge, button, caption, heading, progress_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SafetyTraining`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SafetyTrainingProps {
    /// Whose training.
    #[prop(default)]
    pub person: Prop<SharedString>,
    /// Each course.
    #[prop(default)]
    pub courses: Prop<Vec<SharedString>>,
    /// Each course done, 0 to 100 percent.
    #[prop(default)]
    pub progress: Prop<Vec<f64>>,
    /// When each is due.
    #[prop(default)]
    pub due: Prop<Vec<SharedString>>,
    /// Courses past due.
    #[prop(default)]
    pub overdue: Prop<u32>,
    /// Fill or cells.
    #[prop(default)]
    pub variant: Prop<SafetyTrainingVariant>,
}

/// The looks of [`SafetyTraining`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SafetyTrainingVariant {
    /// Fill bars.
    #[default]
    Fill,
    /// Cell bars.
    Cells,
}

/// What a [`SafetyTraining`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SafetyTrainingEvent {
    /// A course was started.
    #[args(course)]
    Start(u32),
}

/// safety training for a person: each course with how far through and when it is due, how many are overdue, and a course to start.
#[component]
pub fn SafetyTraining(props: SafetyTrainingProps, cx: Scope<SafetyTrainingEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(props.person).variant(HeadingVariant::Section)
                        )
                        .child(
                            badge().label(Prop::bind(move || SharedString::from(props.overdue.get().to_string()))).announce(copy::ST_OVERDUE()).size(Size::Small)
                                .variant(Prop::bind(move || if props.overdue.get() > 0 { BadgeVariant::Accent } else { BadgeVariant::Outline }))
                        )
                )
                .child(
                    dynamic(move || stack().variant(StackVariant::Column).children(props.courses.get().into_iter().enumerate().map(move |(i, c)| { let k = i as u32;
                        stack().variant(StackVariant::Row)
                        .child(progress_bar().label(c).value(props.progress.with(|p| p.get(i).copied().unwrap_or(0.0))).format(copy::ST_PERCENT()).size(Size::Small)
                        .variant(match props.variant.get() { SafetyTrainingVariant::Fill => ProgressBarVariant::Fill, SafetyTrainingVariant::Cells => ProgressBarVariant::Cells }))
                        .child(caption().text(SharedString::from(copy::ST_DUE().replace("{date}", &props.due.with(|d| d.get(i).cloned().unwrap_or_default())))).variant(CaptionVariant::Note))
                        .child(button().label(copy::ST_START()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(SafetyTrainingEvent::Start(k)))).into_element() }).collect::<Vec<_>>()))
                )
        })
    })
}
