//! 0465 TradingPermissionsCard: what the account may trade: each permission ticked with its status, new ones requested in one go. (compose b5d59089)

use ely_nsh_base::{ButtonVariant, CardVariant, CheckboxGroupVariant, button, card, checkbox_group};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TradingPermissionsCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TradingPermissionsCardProps {
    /// Per permission, its status.
    #[prop(default)]
    pub statuses: Prop<Vec<SharedString>>,
    /// The permissions held.
    #[prop(default)]
    pub granted: Prop<Vec<SharedString>>,
    /// Cards or list.
    #[prop(default)]
    pub variant: Prop<TradingPermissionsCardVariant>,
}

/// The looks of [`TradingPermissionsCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TradingPermissionsCardVariant {
    /// One card per permission.
    #[default]
    Card,
    /// A plain list.
    List,
}

/// What a [`TradingPermissionsCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TradingPermissionsCardEvent {
    /// The ticked permissions were requested.
    #[args(permissions)]
    Request(Vec<String>),
}

/// what the account may trade: each permission ticked with its status, new ones requested in one go.
#[component]
pub fn TradingPermissionsCard(props: TradingPermissionsCardProps, cx: Scope<TradingPermissionsCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let picked = signal(Vec::<String>::new());
            effect(move || picked.set(props.granted.with(|g| g.iter().map(|s| s.to_string()).collect())));
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            card().title(copy::TP_TITLE()).variant(CardVariant::Outline)
                .child(
                    checkbox_group().label(copy::TP_TITLE()).items(split(copy::TP_PERMISSIONS())).hints(split(copy::TP_HINTS())).meta(props.statuses)
                        .value(Prop::bind(move || picked.with(|p| p.iter().map(|s| SharedString::from(s.clone())).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { TradingPermissionsCardVariant::Card => CheckboxGroupVariant::Card, TradingPermissionsCardVariant::List => CheckboxGroupVariant::List }))
                        .on_change(move |v: &Vec<String>| picked.set(v.clone()))
                )
                .child(
                    button().label(copy::TP_REQUEST()).variant(ButtonVariant::Primary).on_press(move || cx.emit(TradingPermissionsCardEvent::Request(picked.get())))
                )
        })
    })
}
