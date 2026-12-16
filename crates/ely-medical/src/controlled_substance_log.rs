//! 0907 ControlledSubstanceLog: the register for a controlled medicine: the running balance large, each entry with who, what, kind and when, filtered by kind, and a key to record a count. (compose 7c58d73b)

use ely_nsh_base::{ActivityLogVariant, ButtonVariant, PanelVariant, Size, StackVariant, activity_log, button, number_display, panel, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ControlledSubstanceLog`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ControlledSubstanceLogProps {
    /// The medicine and strength.
    #[prop(default)]
    pub drug: Prop<SharedString>,
    /// Units on hand.
    #[prop(default)]
    pub balance: Prop<f64>,
    /// Who made each entry.
    #[prop(default)]
    pub actors: Prop<Vec<SharedString>>,
    /// What each entry was.
    #[prop(default)]
    pub actions: Prop<Vec<SharedString>>,
    /// Each entry's kind.
    #[prop(default)]
    pub kinds: Prop<Vec<SharedString>>,
    /// When.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// Ledger or lines.
    #[prop(default)]
    pub variant: Prop<ControlledSubstanceLogVariant>,
}

/// The looks of [`ControlledSubstanceLog`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ControlledSubstanceLogVariant {
    /// A ledger.
    #[default]
    Ledger,
    /// Lines.
    Lines,
}

/// What a [`ControlledSubstanceLog`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ControlledSubstanceLogEvent {
    /// A count was asked for.
    Count,
}

/// the register for a controlled medicine: the running balance large, each entry with who, what, kind and when, filtered by kind, and a key to record a count.
#[component]
pub fn ControlledSubstanceLog(props: ControlledSubstanceLogProps, cx: Scope<ControlledSubstanceLogEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(props.drug).variant(PanelVariant::Ruled)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            number_display().label(copy::CS_BALANCE()).value(props.balance).unit(copy::CS_UNITS()).size(Size::Large)
                        )
                        .child(
                            button().label(copy::CS_COUNT()).variant(ButtonVariant::Outline).on_press(move || cx.emit(ControlledSubstanceLogEvent::Count))
                        )
                )
                .child(
                    activity_log().label(copy::CS_LOG()).actors(props.actors).actions(props.actions).kinds(props.kinds).times(props.times).labels(split(copy::CS_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { ControlledSubstanceLogVariant::Ledger => ActivityLogVariant::Ledger, ControlledSubstanceLogVariant::Lines => ActivityLogVariant::Lines }))
                )
        })
    })
}
