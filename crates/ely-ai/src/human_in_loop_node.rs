//! 2609 HumanInLoopNode: a step that waits for a person: what they are asked, who is asked, the time left to answer, and keys to approve or send back. (compose 56501100)

use ely_nsh_base::{ButtonVariant, CountdownVariant, PanelVariant, Size, StackVariant, TextVariant, button, countdown, dropdown_menu, panel, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`HumanInLoopNode`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct HumanInLoopNodeProps {
    /// What the person is asked.
    #[prop(default)]
    pub message: Prop<SharedString>,
    /// Who can be asked.
    #[prop(default)]
    pub people: Prop<Vec<SharedString>>,
    /// Who is asked.
    #[prop(default)]
    pub assignee: Prop<u32>,
    /// When the answer is due, in milliseconds since 1970.
    #[prop(default)]
    pub deadline: Prop<f64>,
    /// Segments or inline.
    #[prop(default)]
    pub variant: Prop<HumanInLoopNodeVariant>,
}

/// The looks of [`HumanInLoopNode`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum HumanInLoopNodeVariant {
    /// Segments.
    #[default]
    Segments,
    /// Inline.
    Inline,
}

/// What a [`HumanInLoopNode`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum HumanInLoopNodeEvent {
    /// Someone was asked.
    #[args(person)]
    Assign(u32),
    /// Approve was pressed.
    Approve,
    /// Send back was pressed.
    Return,
}

/// a step that waits for a person: what they are asked, who is asked, the time left to answer, and keys to approve or send back.
#[component]
pub fn HumanInLoopNode(props: HumanInLoopNodeProps, cx: Scope<HumanInLoopNodeEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::HL_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    text().text(props.message).variant(TextVariant::Card)
                )
                .child(
                    dropdown_menu().label(copy::HL_WHO()).items(props.people).value(props.assignee).checked(copy::HL_CHECKED()).size(Size::Small)
                        .trigger(Prop::bind(move || props.people.with(|p| p.get(props.assignee.get() as usize).cloned().unwrap_or_default())))
                        .on_change(move |i: &u32| cx.emit(HumanInLoopNodeEvent::Assign(*i)))
                )
                .child(
                    countdown().label(copy::HL_LEFT()).target(props.deadline).units(split(copy::HL_UNITS())).done(copy::HL_LATE()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { HumanInLoopNodeVariant::Segments => CountdownVariant::Segments, HumanInLoopNodeVariant::Inline => CountdownVariant::Inline }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::HL_RETURN()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(HumanInLoopNodeEvent::Return))
                        )
                        .child(
                            button().label(copy::HL_APPROVE()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(HumanInLoopNodeEvent::Approve))
                        )
                )
        })
    })
}
