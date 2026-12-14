//! 1105 UpgradeDialog: moving to a bigger plan: the plans to pick as cards with their prices, what is charged today and from the next bill, and a key to confirm. (compose 3f0af7ff)

use ely_nsh_base::{DescriptionListVariant, DialogVariant, LoadingButtonVariant, RadioGroupVariant, Size, description_list, dialog, loading_button, radio_group};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`UpgradeDialog`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct UpgradeDialogProps {
    /// Shown while true.
    #[prop(default)]
    pub open: Prop<bool>,
    /// The plans above the current one.
    #[prop(default)]
    pub plans: Prop<Vec<SharedString>>,
    /// Each plan's price per cycle.
    #[prop(default)]
    pub prices: Prop<Vec<SharedString>>,
    /// What each plan charges today, prorated.
    #[prop(default)]
    pub today: Prop<Vec<SharedString>>,
    /// Upgrading: the key spins.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// An outlined or alarm panel.
    #[prop(default)]
    pub variant: Prop<UpgradeDialogVariant>,
}

/// The looks of [`UpgradeDialog`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum UpgradeDialogVariant {
    /// An outlined panel.
    #[default]
    Outline,
    /// An alarm panel.
    Destructive,
}

/// What a [`UpgradeDialog`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum UpgradeDialogEvent {
    /// The upgrade was confirmed.
    #[args(plan)]
    Upgrade(u32),
    /// The dialog was closed.
    Close,
}

/// moving to a bigger plan: the plans to pick as cards with their prices, what is charged today and from the next bill, and a key to confirm.
#[component]
pub fn UpgradeDialog(props: UpgradeDialogProps, cx: Scope<UpgradeDialogEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let pick = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            dialog().open(props.open).title(copy::UD_TITLE())
                .variant(Prop::bind(move || match props.variant.get() { UpgradeDialogVariant::Outline => DialogVariant::Outline, UpgradeDialogVariant::Destructive => DialogVariant::Destructive }))
                .on_close(move || cx.emit(UpgradeDialogEvent::Close))
                .child(
                    radio_group().label(copy::UD_PLAN()).items(props.plans).meta(props.prices).value(Prop::bind(move || pick.get())).variant(RadioGroupVariant::Card).size(Size::Small).on_change(move |i: &u32| pick.set(*i))
                )
                .child(
                    description_list().title(copy::UD_CHARGES()).terms(split(copy::UD_TERMS())).variant(DescriptionListVariant::Rows)
                        .details(Prop::bind(move || vec![props.today.with(|t| t.get(pick.get() as usize).cloned().unwrap_or_default()), props.prices.with(|p| p.get(pick.get() as usize).cloned().unwrap_or_default())]))
                )
                .child(
                    loading_button().label(copy::UD_CONFIRM()).loading(props.loading).variant(LoadingButtonVariant::Primary).on_press(move || cx.emit(UpgradeDialogEvent::Upgrade(pick.get())))
                )
        })
    })
}
