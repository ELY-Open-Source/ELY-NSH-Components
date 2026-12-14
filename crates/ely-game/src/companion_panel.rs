//! 2127 CompanionPanel: the companions along: each one's portrait and role, how much they trust the player, and what they are told to do: follow, hold or attack. (compose d6285785)

use ely_nsh_base::{AvatarVariant, HeadingVariant, ProgressBarVariant, SegmentedControlVariant, Size, StackVariant, avatar, heading, label, progress_bar, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CompanionPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CompanionPanelProps {
    /// The companions.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each one's role.
    #[prop(default)]
    pub roles: Prop<Vec<SharedString>>,
    /// How much each trusts the player, 0 to 100.
    #[prop(default)]
    pub trust: Prop<Vec<f64>>,
    /// Each one's order.
    #[prop(default)]
    pub orders: Prop<Vec<u32>>,
    /// Outline or solid orders.
    #[prop(default)]
    pub variant: Prop<CompanionPanelVariant>,
}

/// The looks of [`CompanionPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CompanionPanelVariant {
    /// Outline orders.
    #[default]
    Outline,
    /// Solid orders.
    Solid,
}

/// What a [`CompanionPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CompanionPanelEvent {
    /// A companion was given an order.
    #[args(companion, order)]
    Order(u32, u32),
}

/// the companions along: each one's portrait and role, how much they trust the player, and what they are told to do: follow, hold or attack.
#[component]
pub fn CompanionPanel(props: CompanionPanelProps, cx: Scope<CompanionPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let rows = dynamic(move || stack().variant(StackVariant::Column).children(props.names.get().into_iter().enumerate().map(move |(i, n)| { let k = i as u32;
              stack().variant(StackVariant::Row)
                .child(avatar().name(n.clone()).variant(AvatarVariant::Round))
                .child(stack().variant(StackVariant::Column)
                  .child(label().text(n.clone()).note(props.roles.with(|r| r.get(i).cloned().unwrap_or_default())))
                  .child(progress_bar().label(SharedString::from(copy::CN_TRUST().replace("{name}", &n))).value(props.trust.with(|t| t.get(i).copied().unwrap_or(0.0))).variant(ProgressBarVariant::Cells).size(Size::Small)))
                .child(segmented_control().label(SharedString::from(copy::CN_ORDER().replace("{name}", &n))).items(split(copy::CN_ORDERS())).value(props.orders.with(|o| o.get(i).copied().unwrap_or(0))).size(Size::Small)
                  .variant(match props.variant.get() { CompanionPanelVariant::Outline => SegmentedControlVariant::Outline, CompanionPanelVariant::Solid => SegmentedControlVariant::Solid })
                  .on_change(move |o: &u32| cx.emit(CompanionPanelEvent::Order(k, *o))))
                .into_element()
            }).collect::<Vec<_>>()).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::CN_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    rows
                )
        })
    })
}
