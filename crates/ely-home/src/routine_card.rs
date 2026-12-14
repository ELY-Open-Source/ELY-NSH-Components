//! 1592 RoutineCard: one routine on a card: its name, what it does, when it runs next, its trigger tag, a chip to turn it on, and a key to run it now. (compose 7fde77d6)

use ely_nsh_base::{CardVariant, Size, StackVariant, TagVariant, ToggleChipVariant, card, stack, tag, toggle_chip};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RoutineCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RoutineCardProps {
    /// The routine.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// What it does.
    #[prop(default)]
    pub summary: Prop<SharedString>,
    /// When it runs next.
    #[prop(default)]
    pub next: Prop<SharedString>,
    /// What starts it.
    #[prop(default)]
    pub trigger: Prop<SharedString>,
    /// The routine is on.
    #[prop(default)]
    pub pressed: Prop<bool>,
    /// Outline or rail card.
    #[prop(default)]
    pub variant: Prop<RoutineCardVariant>,
}

/// The looks of [`RoutineCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RoutineCardVariant {
    /// An outline card.
    #[default]
    Outline,
    /// A rail card.
    Rail,
}

/// What a [`RoutineCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RoutineCardEvent {
    /// Run now was pressed.
    Run,
    /// The routine was turned on or off.
    #[args(on)]
    Enable(bool),
}

/// one routine on a card: its name, what it does, when it runs next, its trigger tag, a chip to turn it on, and a key to run it now.
#[component]
pub fn RoutineCard(props: RoutineCardProps, cx: Scope<RoutineCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            card().title(props.name).body(props.summary).meta(props.next).action(copy::RN_RUN())
                .variant(Prop::bind(move || match props.variant.get() { RoutineCardVariant::Outline => CardVariant::Outline, RoutineCardVariant::Rail => CardVariant::Rail }))
                .on_action(move || cx.emit(RoutineCardEvent::Run))
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            tag().label(props.trigger).variant(TagVariant::Outline).size(Size::Small)
                        )
                        .child(
                            toggle_chip().label(copy::RN_ON()).pressed(props.pressed).variant(ToggleChipVariant::Accent).size(Size::Small).on_change(move |v: &bool| cx.emit(RoutineCardEvent::Enable(*v)))
                        )
                )
        })
    })
}
