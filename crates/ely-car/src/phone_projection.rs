//! 1656 PhoneProjection: the way into phone mirroring: whether a phone is linked, the phones the car knows, and a key to connect. (compose eaaaed5c)

use ely_nsh_base::{LoadingButtonVariant, PanelVariant, RadioGroupVariant, Size, StatusDotVariant, loading_button, panel, radio_group, status_dot};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PhoneProjection`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PhoneProjectionProps {
    /// The phones the car knows.
    #[prop(default)]
    pub phones: Prop<Vec<SharedString>>,
    /// The phone chosen.
    #[prop(default)]
    pub value: Prop<u32>,
    /// A phone is linked.
    #[prop(default)]
    pub connected: Prop<bool>,
    /// Connecting.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// A list or cards.
    #[prop(default)]
    pub variant: Prop<PhoneProjectionVariant>,
}

/// The looks of [`PhoneProjection`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PhoneProjectionVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`PhoneProjection`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PhoneProjectionEvent {
    /// Connect was pressed.
    #[args(phone)]
    Connect(u32),
}

/// the way into phone mirroring: whether a phone is linked, the phones the car knows, and a key to connect.
#[component]
pub fn PhoneProjection(props: PhoneProjectionProps, cx: Scope<PhoneProjectionEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let chosen = signal(props.value.get_untracked());
            effect(move || chosen.set(props.value.get()));
            panel().title(copy::PP_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    status_dot().label(Prop::bind(move || SharedString::from(if props.connected.get() { copy::PP_LINKED() } else { copy::PP_NONE() }))).variant(Prop::bind(move || if props.connected.get() { StatusDotVariant::Online } else { StatusDotVariant::Offline }))
                )
                .child(
                    radio_group().label(copy::PP_PHONES()).items(props.phones).value(Prop::bind(move || chosen.get())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { PhoneProjectionVariant::List => RadioGroupVariant::List, PhoneProjectionVariant::Card => RadioGroupVariant::Card }))
                        .on_change(move |i: &u32| chosen.set(*i))
                )
                .child(
                    loading_button().label(copy::PP_CONNECT()).loading(props.loading).variant(LoadingButtonVariant::Primary).on_press(move || cx.emit(PhoneProjectionEvent::Connect(chosen.get())))
                )
        })
    })
}
