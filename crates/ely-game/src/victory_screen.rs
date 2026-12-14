//! 2106 VictoryScreen: the level won: the rank earned as lit pads, the experience gained filling toward the next level, the rewards picked up, and a key to go on. (compose d6285785)

use ely_nsh_base::{ButtonVariant, HeadingVariant, ListVariant, PanelVariant, RatingVariant, Size, button, heading, list, panel, progress_bar, rating};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`VictoryScreen`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VictoryScreenProps {
    /// The rank earned, 1 to 5.
    #[prop(default)]
    pub rank: Prop<u32>,
    /// Experience toward the next level, 0 to 100.
    #[prop(default)]
    pub xp: Prop<f64>,
    /// Experience gained.
    #[prop(default)]
    pub gained: Prop<u32>,
    /// The rewards picked up.
    #[prop(default)]
    pub rewards: Prop<Vec<SharedString>>,
    /// Pads or bars.
    #[prop(default)]
    pub variant: Prop<VictoryScreenVariant>,
}

/// The looks of [`VictoryScreen`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VictoryScreenVariant {
    /// Pads.
    #[default]
    Pads,
    /// Bars.
    Bars,
}

/// What a [`VictoryScreen`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VictoryScreenEvent {
    /// Continue was pressed.
    Continue,
}

/// the level won: the rank earned as lit pads, the experience gained filling toward the next level, the rewards picked up, and a key to go on.
#[component]
pub fn VictoryScreen(props: VictoryScreenProps, cx: Scope<VictoryScreenEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            panel().title(copy::VS_TITLE()).variant(PanelVariant::Ink)
                .child(
                    heading().text(copy::VS_HEADLINE()).variant(HeadingVariant::Display)
                )
                .child(
                    rating().label(copy::VS_RANK()).total(5u32).value(props.rank).step(copy::VS_STEP()).format(copy::VS_OF()).disabled(true)
                        .variant(Prop::bind(move || match props.variant.get() { VictoryScreenVariant::Pads => RatingVariant::Pads, VictoryScreenVariant::Bars => RatingVariant::Bars }))
                )
                .child(
                    progress_bar().label(Prop::bind(move || SharedString::from(copy::VS_XP().replace("{n}", &props.gained.get().to_string())))).value(props.xp).format(copy::VS_PERCENT())
                )
                .child(
                    list().label(copy::VS_REWARDS()).items(props.rewards).empty(copy::VS_NONE()).variant(ListVariant::Index).size(Size::Small)
                )
                .child(
                    button().label(copy::VS_CONTINUE()).variant(ButtonVariant::Primary).on_press(move || cx.emit(VictoryScreenEvent::Continue))
                )
        })
    })
}
