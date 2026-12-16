//! 0997 StudentProfile: one student in full: their card with streak, average and attendance, marks over the term as a sparkline, their record details, their support needs as tags, and a key to message them. (compose 06b0671c)

use ely_nsh_base::{DescriptionListVariant, Size, SparklineVariant, StackVariant, TagVariant, UserCardVariant, description_list, sparkline, stack, tag, user_card};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`StudentProfile`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StudentProfileProps {
    /// The student.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Class and year.
    #[prop(default)]
    pub bio: Prop<SharedString>,
    /// Their photo.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// Average, attendance and streak.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// Marks over the term.
    #[prop(default)]
    pub marks: Prop<Vec<f64>>,
    /// Number, guardian, guardian phone, birth date.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// Support needs.
    #[prop(default)]
    pub needs: Prop<Vec<SharedString>>,
    /// Card or hover card.
    #[prop(default)]
    pub variant: Prop<StudentProfileVariant>,
}

/// The looks of [`StudentProfile`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StudentProfileVariant {
    /// A card.
    #[default]
    Card,
    /// A hover card.
    Hover,
}

/// What a [`StudentProfile`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StudentProfileEvent {
    /// Messaging was asked for.
    Message,
}

/// one student in full: their card with streak, average and attendance, marks over the term as a sparkline, their record details, their support needs as tags, and a key to message them.
#[component]
pub fn StudentProfile(props: StudentProfileProps, cx: Scope<StudentProfileEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let needs = dynamic(move || stack().variant(StackVariant::Row).children(props.needs.get().into_iter().map(|n| tag().label(n).variant(TagVariant::Rail).size(Size::Small))).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    user_card().name(props.name).bio(props.bio).src(props.src).stats(split(copy::SF_STATS())).values(props.values).labels(split(copy::SF_WORDS())).presence(3)
                        .variant(Prop::bind(move || match props.variant.get() { StudentProfileVariant::Card => UserCardVariant::Card, StudentProfileVariant::Hover => UserCardVariant::Hover }))
                        .on_message(move || cx.emit(StudentProfileEvent::Message))
                )
                .child(
                    sparkline().label(copy::SF_MARKS()).values(props.marks).unit(copy::SF_UNIT()).variant(SparklineVariant::Line)
                )
                .child(
                    description_list().title(copy::SF_RECORD()).terms(split(copy::SF_TERMS())).details(props.details).variant(DescriptionListVariant::Rows)
                )
                .child(
                    needs
                )
        })
    })
}
