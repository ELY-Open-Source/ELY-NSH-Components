//! 1011 ScholarshipCard: one scholarship to apply for: its name and sponsor, the award in large figures, who can apply, the time left to the deadline, and a key to apply. (compose 0ca0a536)

use ely_nsh_base::{CardVariant, CountdownVariant, ListVariant, Size, card, countdown, list, number_display};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ScholarshipCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ScholarshipCardProps {
    /// The scholarship.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Who funds it.
    #[prop(default)]
    pub sponsor: Prop<SharedString>,
    /// The award.
    #[prop(default)]
    pub amount: Prop<f64>,
    /// The award's currency.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Who can apply.
    #[prop(default)]
    pub rules: Prop<Vec<SharedString>>,
    /// The deadline, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub deadline: Prop<f64>,
    /// Outline or ink card.
    #[prop(default)]
    pub variant: Prop<ScholarshipCardVariant>,
}

/// The looks of [`ScholarshipCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ScholarshipCardVariant {
    /// An outlined card.
    #[default]
    Outline,
    /// An ink card.
    Ink,
}

/// What a [`ScholarshipCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ScholarshipCardEvent {
    /// Applying was asked for.
    Apply,
}

/// one scholarship to apply for: its name and sponsor, the award in large figures, who can apply, the time left to the deadline, and a key to apply.
#[component]
pub fn ScholarshipCard(props: ScholarshipCardProps, cx: Scope<ScholarshipCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            card().title(props.name).meta(props.sponsor).action(copy::SH_APPLY())
                .variant(Prop::bind(move || match props.variant.get() { ScholarshipCardVariant::Outline => CardVariant::Outline, ScholarshipCardVariant::Ink => CardVariant::Ink }))
                .on_action(move || cx.emit(ScholarshipCardEvent::Apply))
                .child(
                    number_display().label(copy::SH_AWARD()).value(props.amount).decimals(0).unit(props.currency).size(Size::Large)
                )
                .child(
                    list().label(copy::SH_RULES()).items(props.rules).empty(copy::SH_OPEN()).variant(ListVariant::Index).size(Size::Small)
                )
                .child(
                    countdown().label(copy::SH_CLOSES()).target(props.deadline).units(split(copy::SH_UNITS())).done(copy::SH_CLOSED()).variant(CountdownVariant::Inline).size(Size::Small)
                )
        })
    })
}
