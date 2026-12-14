//! 1882 ProfileStats: a profile's figures side by side: posts, followers and following, each rolling like an odometer, each a key to its list. (compose 514165b9)

use ely_nsh_base::{ButtonVariant, DividerVariant, NumberDisplayVariant, Size, StackVariant, button, divider, number_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ProfileStats`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ProfileStatsProps {
    /// Posts, followers and following.
    #[prop(default)]
    pub values: Prop<Vec<f64>>,
    /// Plain or signed figures.
    #[prop(default)]
    pub variant: Prop<ProfileStatsVariant>,
}

/// The looks of [`ProfileStats`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ProfileStatsVariant {
    /// Plain figures.
    #[default]
    Plain,
    /// Signed figures.
    Delta,
}

/// What a [`ProfileStats`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ProfileStatsEvent {
    /// A figure's list was opened: 0 posts, 1 followers, 2 following.
    #[args(figure)]
    Open(u32),
}

/// a profile's figures side by side: posts, followers and following, each rolling like an odometer, each a key to its list.
#[component]
pub fn ProfileStats(props: ProfileStatsProps, cx: Scope<ProfileStatsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let cells = dynamic(move || stack().variant(StackVariant::Row).children(ely_nsh_base::copy::parts(copy::PS_ITEMS()).into_iter().enumerate().map(move |(i, k)| stack().variant(StackVariant::Column)
              .child(number_display().value(props.values.with(|v| v.get(i).copied().unwrap_or(0.0))).decimals(0u32).size(Size::Large)
                .variant(match props.variant.get() { ProfileStatsVariant::Plain => NumberDisplayVariant::Plain, ProfileStatsVariant::Delta => NumberDisplayVariant::Delta }))
              .child(button().label(SharedString::from(k)).variant(ButtonVariant::Link).size(Size::Small).on_press(move || cx.emit(ProfileStatsEvent::Open(i as u32)))))).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    divider().variant(DividerVariant::Rule)
                )
                .child(
                    cells
                )
                .child(
                    divider().variant(DividerVariant::Rule)
                )
        })
    })
}
