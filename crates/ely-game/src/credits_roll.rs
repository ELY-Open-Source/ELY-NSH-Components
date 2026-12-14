//! 2104 CreditsRoll: the credits: the studio's mark, each department with its people, rolling up the screen, with a key to skip. (compose d6285785)

use ely_nsh_base::{ButtonVariant, DescriptionListVariant, LogoVariant, Size, StackVariant, button, description_list, logo, scroll_area, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CreditsRoll`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CreditsRollProps {
    /// The studio.
    #[prop(default)]
    pub studio: Prop<SharedString>,
    /// Each credit's role.
    #[prop(default)]
    pub roles: Prop<Vec<SharedString>>,
    /// Who held each role.
    #[prop(default)]
    pub people: Prop<Vec<SharedString>>,
    /// Rows or cells.
    #[prop(default)]
    pub variant: Prop<CreditsRollVariant>,
}

/// The looks of [`CreditsRoll`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CreditsRollVariant {
    /// Rows.
    #[default]
    Rows,
    /// Cells.
    Cells,
}

/// What a [`CreditsRoll`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CreditsRollEvent {
    /// Skip was pressed.
    Skip,
}

/// the credits: the studio's mark, each department with its people, rolling up the screen, with a key to skip.
#[component]
pub fn CreditsRoll(props: CreditsRollProps, cx: Scope<CreditsRollEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    logo().mark(props.studio).label(props.studio).variant(LogoVariant::Mark)
                )
                .child(
                    scroll_area().label(copy::CD_TITLE())
                        .child(
                            description_list().title(copy::CD_TITLE()).terms(props.roles).details(props.people)
                                .variant(Prop::bind(move || match props.variant.get() { CreditsRollVariant::Rows => DescriptionListVariant::Rows, CreditsRollVariant::Cells => DescriptionListVariant::Cells }))
                        )
                )
                .child(
                    button().label(copy::CD_SKIP()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(CreditsRollEvent::Skip))
                )
        })
    })
}
