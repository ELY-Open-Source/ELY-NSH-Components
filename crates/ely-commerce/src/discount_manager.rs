//! 0696 DiscountManager: the shop's discount codes as rows: each code, how far through its use limit as a bar, a switch to turn it on or off, and a key for a new one. (compose bb3b4726)

use ely_nsh_base::{ButtonVariant, CodeVariant, PanelVariant, Size, StackVariant, SwitchVariant, button, code, panel, progress_bar, stack, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DiscountManager`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DiscountManagerProps {
    /// The codes.
    #[prop(default)]
    pub codes: Prop<Vec<SharedString>>,
    /// Times each was used.
    #[prop(default)]
    pub uses: Prop<Vec<u32>>,
    /// Each code's use limit.
    #[prop(default)]
    pub limits: Prop<Vec<u32>>,
    /// The codes switched on.
    #[prop(default)]
    pub active: Prop<Vec<u32>>,
    /// Filled or dot switches.
    #[prop(default)]
    pub variant: Prop<DiscountManagerVariant>,
}

/// The looks of [`DiscountManager`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DiscountManagerVariant {
    /// Filled switches.
    #[default]
    Fill,
    /// Dot switches.
    Dot,
}

/// What a [`DiscountManager`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DiscountManagerEvent {
    /// A code was switched.
    #[args(index, on)]
    Toggle(u32, bool),
    /// A new code was asked for.
    New,
}

/// the shop's discount codes as rows: each code, how far through its use limit as a bar, a switch to turn it on or off, and a key for a new one.
#[component]
pub fn DiscountManager(props: DiscountManagerProps, cx: Scope<DiscountManagerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let rows = dynamic(move || stack().variant(StackVariant::Column).children(props.codes.get().into_iter().enumerate().map(|(i, name)| {
                let (used, limit) = (props.uses.with(|u| u.get(i).copied().unwrap_or_default()), props.limits.with(|l| l.get(i).copied().unwrap_or_default()).max(1));
                stack().variant(StackVariant::Row)
                    .child(code().text(name.clone()).variant(CodeVariant::Ink))
                    .child(progress_bar().label(SharedString::from(copy::DM_USED().replace("{n}", &used.to_string()).replace("{max}", &limit.to_string()))).value(used as f64 / limit as f64).format(copy::DM_FORMAT()).size(Size::Small))
                    .child(switch().label(SharedString::from(copy::DM_SWITCH().replace("{code}", &name))).on(copy::DM_ON()).off(copy::DM_OFF()).checked(props.active.with(|a| a.contains(&(i as u32))))
                        .variant(match props.variant.get() { DiscountManagerVariant::Fill => SwitchVariant::Fill, DiscountManagerVariant::Dot => SwitchVariant::Dot })
                        .on_change(move |v: &bool| cx.emit(DiscountManagerEvent::Toggle(i as u32, *v))))
            })).into_element());
            panel().title(copy::DM_TITLE()).variant(PanelVariant::Ruled)
                .child(rows)
                .child(
                    button().label(copy::DM_NEW()).variant(ButtonVariant::Outline).on_press(move || cx.emit(DiscountManagerEvent::New))
                )
        })
    })
}
