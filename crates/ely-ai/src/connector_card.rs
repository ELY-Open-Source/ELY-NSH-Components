//! 2568 ConnectorCard: one connector: its name and what it reaches, whether it is connected, the scopes it may use to tick, and a key to connect or disconnect. (compose 20975926)

use ely_nsh_base::{CardVariant, Size, card, checkbox_group};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ConnectorCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ConnectorCardProps {
    /// The connector.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// What it reaches.
    #[prop(default)]
    pub about: Prop<SharedString>,
    /// It is connected.
    #[prop(default)]
    pub connected: Prop<bool>,
    /// The scopes it can ask for.
    #[prop(default)]
    pub scopes: Prop<Vec<SharedString>>,
    /// The scopes granted.
    #[prop(default)]
    pub granted: Prop<Vec<SharedString>>,
    /// Outline, ink or a rail.
    #[prop(default)]
    pub variant: Prop<ConnectorCardVariant>,
}

/// The looks of [`ConnectorCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ConnectorCardVariant {
    /// Outline.
    #[default]
    Outline,
    /// Ink.
    Ink,
    /// A rail.
    Rail,
}

/// What a [`ConnectorCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ConnectorCardEvent {
    /// Connect or disconnect was pressed.
    #[args(connect)]
    Connect(bool),
    /// The scopes were changed.
    #[args(scopes)]
    Scopes(Vec<String>),
}

/// one connector: its name and what it reaches, whether it is connected, the scopes it may use to tick, and a key to connect or disconnect.
#[component]
pub fn ConnectorCard(props: ConnectorCardProps, cx: Scope<ConnectorCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            card().title(props.name).body(props.about)
                .meta(Prop::bind(move || SharedString::from(if props.connected.get() { copy::CN_CONNECTED() } else { copy::CN_OFF() })))
                .action(Prop::bind(move || SharedString::from(if props.connected.get() { copy::CN_DISCONNECT() } else { copy::CN_CONNECT() })))
                .variant(Prop::bind(move || match props.variant.get() { ConnectorCardVariant::Outline => CardVariant::Outline, ConnectorCardVariant::Ink => CardVariant::Ink, ConnectorCardVariant::Rail => CardVariant::Rail }))
                .on_action(move || cx.emit(ConnectorCardEvent::Connect(!props.connected.get_untracked())))
                .child(
                    checkbox_group().label(copy::CN_SCOPES()).items(props.scopes).value(props.granted).size(Size::Small).disabled(Prop::bind(move || !props.connected.get()))
                        .on_change(move |v: &Vec<String>| cx.emit(ConnectorCardEvent::Scopes(v.clone())))
                )
        })
    })
}
