//! 0969 AssignmentCard: one piece of homework: its title and course, the brief, points and kind as facts, its state on a tag, the time left to the deadline, and a key to open it. (compose 0ca0a536)

use ely_nsh_base::{CardVariant, CountdownVariant, DescriptionListVariant, Size, StackVariant, TagVariant, card, countdown, description_list, stack, tag};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AssignmentCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AssignmentCardProps {
    /// The assignment.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The course it is for.
    #[prop(default)]
    pub course: Prop<SharedString>,
    /// What to do, in a line.
    #[prop(default)]
    pub brief: Prop<SharedString>,
    /// Points and kind.
    #[prop(default)]
    pub facts: Prop<Vec<SharedString>>,
    /// Not started, in progress, handed in or graded.
    #[prop(default)]
    pub state: Prop<SharedString>,
    /// The deadline, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub due: Prop<f64>,
    /// Outline, ink or rail card.
    #[prop(default)]
    pub variant: Prop<AssignmentCardVariant>,
}

/// The looks of [`AssignmentCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AssignmentCardVariant {
    /// An outlined card.
    #[default]
    Outline,
    /// An ink card.
    Ink,
    /// A rail card.
    Rail,
}

/// What a [`AssignmentCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AssignmentCardEvent {
    /// Opening it was asked for.
    Open,
}

/// one piece of homework: its title and course, the brief, points and kind as facts, its state on a tag, the time left to the deadline, and a key to open it.
#[component]
pub fn AssignmentCard(props: AssignmentCardProps, cx: Scope<AssignmentCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            card().title(props.title).body(props.brief).meta(props.course).action(copy::AC_OPEN())
                .variant(Prop::bind(move || match props.variant.get() { AssignmentCardVariant::Outline => CardVariant::Outline, AssignmentCardVariant::Ink => CardVariant::Ink, AssignmentCardVariant::Rail => CardVariant::Rail }))
                .on_action(move || cx.emit(AssignmentCardEvent::Open))
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            tag().label(props.state).variant(TagVariant::Ink).size(Size::Small)
                        )
                        .child(
                            countdown().label(copy::AC_DUE()).target(props.due).units(split(copy::AC_UNITS())).done(copy::AC_LATE()).variant(CountdownVariant::Inline).size(Size::Small)
                        )
                )
                .child(
                    description_list().title(copy::AC_FACTS()).terms(split(copy::AC_TERMS())).details(props.facts).variant(DescriptionListVariant::Cells)
                )
        })
    })
}
