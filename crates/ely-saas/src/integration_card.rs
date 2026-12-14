//! 1126 IntegrationCard: one app to connect: its mark and name, what it does, what it may read and write, a lamp for whether it is connected, and a key to connect or one to disconnect after a confirm. (compose 3f0af7ff)

use ely_nsh_base::{AvatarVariant, ButtonVariant, CardVariant, LedIndicatorVariant, ListVariant, Size, StackVariant, avatar, button, card, inline_confirm, led_indicator, list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`IntegrationCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct IntegrationCardProps {
    /// The app.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// What it does.
    #[prop(default)]
    pub summary: Prop<SharedString>,
    /// Its mark.
    #[prop(default)]
    pub logo: Prop<SharedString>,
    /// What it may read and write.
    #[prop(default)]
    pub scopes: Prop<Vec<SharedString>>,
    /// Connected now.
    #[prop(default)]
    pub connected: Prop<bool>,
    /// Outlined, ink or railed card.
    #[prop(default)]
    pub variant: Prop<IntegrationCardVariant>,
}

/// The looks of [`IntegrationCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum IntegrationCardVariant {
    /// Outlined.
    #[default]
    Outline,
    /// Ink.
    Ink,
    /// A rail.
    Rail,
}

/// What a [`IntegrationCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum IntegrationCardEvent {
    /// Connecting was asked for.
    Connect,
    /// Disconnecting was confirmed.
    Disconnect,
}

/// one app to connect: its mark and name, what it does, what it may read and write, a lamp for whether it is connected, and a key to connect or one to disconnect after a confirm.
#[component]
pub fn IntegrationCard(props: IntegrationCardProps, cx: Scope<IntegrationCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let action = dynamic(move || if props.connected.get() {
                inline_confirm().action(copy::IC_DISCONNECT()).prompt(SharedString::from(copy::IC_SURE().replace("{name}", &props.name.get()))).confirm(copy::IC_YES()).cancel(copy::IC_NO()).done(copy::IC_DONE()).size(Size::Small)
                    .on_confirm(move || cx.emit(IntegrationCardEvent::Disconnect)).into_element()
            } else { button().label(copy::IC_CONNECT()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(IntegrationCardEvent::Connect)).into_element() });
            card().title(props.name).body(props.summary)
                .variant(Prop::bind(move || match props.variant.get() { IntegrationCardVariant::Outline => CardVariant::Outline, IntegrationCardVariant::Ink => CardVariant::Ink, IntegrationCardVariant::Rail => CardVariant::Rail }))
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            avatar().name(props.name).src(props.logo).variant(AvatarVariant::Square).size(Size::Small)
                        )
                        .child(
                            led_indicator().label(copy::IC_STATE()).lit(props.connected).on(copy::IC_ON()).off(copy::IC_OFF()).variant(LedIndicatorVariant::Signal).size(Size::Small)
                        )
                )
                .child(
                    list().label(copy::IC_SCOPES()).items(props.scopes).variant(ListVariant::Index).size(Size::Small)
                )
                .child(
                    action
                )
        })
    })
}
