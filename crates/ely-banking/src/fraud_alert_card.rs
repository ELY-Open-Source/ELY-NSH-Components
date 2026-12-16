//! 0581 FraudAlertCard: a possible fraud flagged: a lit notification asking whether it was you, the charge's details under it. (compose e926d1c2)

use ely_nsh_base::{DescriptionListVariant, NotificationVariant, PanelVariant, description_list, notification, panel};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FraudAlertCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FraudAlertCardProps {
    /// What was flagged.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// When, as the caller writes it.
    #[prop(default)]
    pub time: Prop<SharedString>,
    /// Merchant, amount, card and place, as the caller writes them.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// Ink or ruled panel.
    #[prop(default)]
    pub variant: Prop<FraudAlertCardVariant>,
}

/// The looks of [`FraudAlertCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FraudAlertCardVariant {
    /// An inverted panel.
    #[default]
    Ink,
    /// A ruled panel.
    Ruled,
}

/// What a [`FraudAlertCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FraudAlertCardEvent {
    /// It was confirmed as the holder's.
    Mine,
    /// It was reported as fraud.
    NotMine,
}

/// a possible fraud flagged: a lit notification asking whether it was you, the charge's details under it.
#[component]
pub fn FraudAlertCard(props: FraudAlertCardProps, cx: Scope<FraudAlertCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::FA_TITLE())
                .variant(Prop::bind(move || match props.variant.get() { FraudAlertCardVariant::Ink => PanelVariant::Ink, FraudAlertCardVariant::Ruled => PanelVariant::Ruled }))
                .child(
                    notification().title(props.title).body(copy::FA_ASK()).time(props.time).actions(split(copy::FA_ACTIONS())).unread(copy::FA_UNREAD()).lit(true).variant(NotificationVariant::Card)
                        .on_action(move |i: &u32| cx.emit(if *i == 0 { FraudAlertCardEvent::NotMine } else { FraudAlertCardEvent::Mine }))
                )
                .child(
                    description_list().title(copy::FA_CHARGE()).terms(split(copy::FA_CHARGE_NAMES())).details(props.details).variant(DescriptionListVariant::Cells)
                )
        })
    })
}
