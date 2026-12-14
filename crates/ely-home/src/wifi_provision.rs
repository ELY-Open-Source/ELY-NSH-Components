//! 1599 WifiProvision: giving a new device the Wi‑Fi: the network with its signal, the password, and a key to connect, busy while it joins. (compose 7fde77d6)

use ely_nsh_base::{LoadingButtonVariant, SelectItem, SelectVariant, SignalBarsVariant, Size, StackVariant, loading_button, password_field, select, signal_bars, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WifiProvision`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WifiProvisionProps {
    /// The networks in range.
    #[prop(default)]
    pub networks: Prop<Vec<SharedString>>,
    /// The chosen network's signal bars, 0 to 4.
    #[prop(default)]
    pub bars: Prop<u32>,
    /// The device is joining.
    #[prop(default)]
    pub running: Prop<bool>,
    /// The password was refused.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// Signal or ink bars.
    #[prop(default)]
    pub variant: Prop<WifiProvisionVariant>,
}

/// The looks of [`WifiProvision`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WifiProvisionVariant {
    /// Signal bars.
    #[default]
    Signal,
    /// Ink bars.
    Ink,
}

/// What a [`WifiProvision`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WifiProvisionEvent {
    /// Another network was chosen.
    #[args(index)]
    Network(String),
    /// Connect was pressed with this password.
    #[args(password)]
    Connect(String),
}

/// giving a new device the Wi‑Fi: the network with its signal, the password, and a key to connect, busy while it joins.
#[component]
pub fn WifiProvision(props: WifiProvisionProps, cx: Scope<WifiProvisionEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let items = move || props.networks.with(|d| d.iter().enumerate().map(|(i, n)| SelectItem::new(i.to_string(), n.clone())).collect::<Vec<_>>());
            let pass = signal(String::new());
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            select().label(copy::WF_NETWORK()).items(Prop::bind(items)).placeholder(copy::WF_PICK()).variant(SelectVariant::Outline).size(Size::Small).on_change(move |v: &String| cx.emit(WifiProvisionEvent::Network(v.clone())))
                        )
                        .child(
                            signal_bars().label(copy::WF_SIGNAL()).value(props.bars).total(4).labels(split(copy::WF_BARS())).size(Size::Small)
                                .variant(Prop::bind(move || match props.variant.get() { WifiProvisionVariant::Signal => SignalBarsVariant::Signal, WifiProvisionVariant::Ink => SignalBarsVariant::Ink }))
                        )
                )
                .child(
                    password_field().label(copy::WF_PASSWORD()).hint(copy::WF_HINT()).reveal(copy::WF_REVEAL()).invalid(props.invalid).size(Size::Small).on_change(move |t: &String| pass.set(t.clone()))
                )
                .child(
                    loading_button().label(copy::WF_CONNECT()).loading(props.running).variant(LoadingButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(WifiProvisionEvent::Connect(pass.get())))
                )
        })
    })
}
