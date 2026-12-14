//! 2307 OutageTicket: an outage ticket: its number, where the job stands from reported to restored, its details, and a key to move it on. (compose df1b3680)

use ely_nsh_base::{ButtonVariant, DescriptionListVariant, HeadingVariant, StackVariant, StepIndicatorVariant, button, description_list, heading, stack, step_indicator};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`OutageTicket`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct OutageTicketProps {
    /// The ticket number.
    #[prop(default)]
    pub id: Prop<SharedString>,
    /// The stage now, from 0.
    #[prop(default)]
    pub stage: Prop<u32>,
    /// Cause, customers out, crew and restore time.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// Stops or numbers.
    #[prop(default)]
    pub variant: Prop<OutageTicketVariant>,
}

/// The looks of [`OutageTicket`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OutageTicketVariant {
    /// Stops.
    #[default]
    Stops,
    /// Numbers.
    Numbered,
}

/// What a [`OutageTicket`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OutageTicketEvent {
    /// The ticket moved to a stage.
    #[args(stage)]
    Stage(u32),
}

/// an outage ticket: its number, where the job stands from reported to restored, its details, and a key to move it on.
#[component]
pub fn OutageTicket(props: OutageTicketProps, cx: Scope<OutageTicketEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let stage = signal(props.stage.get_untracked());
            effect(move || stage.set(props.stage.get()));
            let last = split(copy::OT_STAGES()).len().saturating_sub(1) as u32;
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::OT_TITLE()).index(props.id).variant(HeadingVariant::Title)
                )
                .child(
                    step_indicator().items(split(copy::OT_STAGES())).value(Prop::bind(move || stage.get())).step_label(copy::OT_STEP()).complete(copy::OT_COMPLETE()).current(copy::OT_CURRENT()).upcoming(copy::OT_UPCOMING())
                        .variant(Prop::bind(move || match props.variant.get() { OutageTicketVariant::Stops => StepIndicatorVariant::Stops, OutageTicketVariant::Numbered => StepIndicatorVariant::Numbered }))
                )
                .child(
                    description_list().title(copy::OT_DETAILS()).terms(split(copy::OT_TERMS())).details(props.details).variant(DescriptionListVariant::Rows)
                )
                .child(
                    button().label(copy::OT_ADVANCE()).variant(ButtonVariant::Primary).on_press(move || { let n = (stage.get_untracked() + 1).min(last); stage.set(n); cx.emit(OutageTicketEvent::Stage(n)) })
                )
        })
    })
}
