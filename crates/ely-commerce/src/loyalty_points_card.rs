//! 0669 LoyaltyPointsCard: the points balance as a reading with its recent trace, a bar to the next reward and a key to redeem once there. (compose bb3b4726)

use ely_nsh_base::{ButtonVariant, StackVariant, StatCardVariant, TextVariant, button, progress_bar, stack, stat_card, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LoyaltyPointsCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LoyaltyPointsCardProps {
    /// The points held.
    #[prop(default)]
    pub points: Prop<f64>,
    /// The points the next reward needs.
    #[prop(default)]
    pub goal: Prop<f64>,
    /// The balance over recent months, oldest first.
    #[prop(default)]
    pub trend: Prop<Vec<f32>>,
    /// A plate or ink card.
    #[prop(default)]
    pub variant: Prop<LoyaltyPointsCardVariant>,
}

/// The looks of [`LoyaltyPointsCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LoyaltyPointsCardVariant {
    /// A plate.
    #[default]
    Plate,
    /// An inverted card.
    Ink,
}

/// What a [`LoyaltyPointsCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LoyaltyPointsCardEvent {
    /// Redeeming was asked for.
    Redeem,
}

/// the points balance as a reading with its recent trace, a bar to the next reward and a key to redeem once there.
#[component]
pub fn LoyaltyPointsCard(props: LoyaltyPointsCardProps, cx: Scope<LoyaltyPointsCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    stat_card().label(copy::LP_POINTS()).value(Prop::bind(move || SharedString::from(format!("{:.0}", props.points.get())))).period(copy::LP_PERIOD()).trend(props.trend)
                        .variant(Prop::bind(move || match props.variant.get() { LoyaltyPointsCardVariant::Plate => StatCardVariant::Plate, LoyaltyPointsCardVariant::Ink => StatCardVariant::Ink }))
                )
                .child(
                    progress_bar().label(copy::LP_NEXT()).value(Prop::bind(move || (props.points.get() / props.goal.get().max(1.0)).min(1.0))).format(copy::LP_FORMAT())
                )
                .child(
                    text().variant(TextVariant::Muted).text(Prop::bind(move || SharedString::from(copy::LP_LEFT().replace("{n}", &format!("{:.0}", (props.goal.get() - props.points.get()).max(0.0))))))
                )
                .child(
                    button().label(copy::LP_REDEEM()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || props.points.get() < props.goal.get())).on_press(move || cx.emit(LoyaltyPointsCardEvent::Redeem))
                )
        })
    })
}
