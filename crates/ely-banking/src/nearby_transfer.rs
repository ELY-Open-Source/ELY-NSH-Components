//! 0507 NearbyTransfer: paying the phone held close: bars of how near it is, a lamp once paired, who it belongs to, a held key to send. (compose e926d1c2)

use ely_nsh_base::{AvatarVariant, HoldButtonVariant, LedIndicatorVariant, PanelVariant, SignalBarsVariant, Size, StackVariant, avatar, hold_button, led_indicator, number_display, panel, signal_bars, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`NearbyTransfer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct NearbyTransferProps {
    /// The paired phone's owner; empty while searching.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// How near, 0 to 5 bars.
    #[prop(default)]
    pub strength: Prop<u32>,
    /// The amount to send.
    #[prop(default)]
    pub amount: Prop<f64>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Signal or ink bars.
    #[prop(default)]
    pub variant: Prop<NearbyTransferVariant>,
}

/// The looks of [`NearbyTransfer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum NearbyTransferVariant {
    /// Signal bars.
    #[default]
    Signal,
    /// Ink bars.
    Ink,
}

/// What a [`NearbyTransfer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NearbyTransferEvent {
    /// Sending was confirmed.
    Send,
}

/// paying the phone held close: bars of how near it is, a lamp once paired, who it belongs to, a held key to send.
#[component]
pub fn NearbyTransfer(props: NearbyTransferProps, cx: Scope<NearbyTransferEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            panel().title(copy::NT_TITLE()).variant(PanelVariant::Inset)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            signal_bars().label(copy::NT_NEAR()).value(props.strength).total(5).labels(ely_nsh_base::copy::parts(copy::NT_BARS()).into_iter().map(SharedString::from).collect::<Vec<_>>())
                                .variant(Prop::bind(move || match props.variant.get() { NearbyTransferVariant::Signal => SignalBarsVariant::Signal, NearbyTransferVariant::Ink => SignalBarsVariant::Ink }))
                        )
                        .child(
                            led_indicator().label(copy::NT_PAIRED()).lit(Prop::bind(move || !props.name.with(|n| n.is_empty()))).on(copy::NT_ON()).off(copy::NT_OFF()).variant(LedIndicatorVariant::Accent)
                        )
                )
                .child(
                    avatar().name(Prop::bind(move || props.name.get())).variant(AvatarVariant::Round).size(Size::Large)
                )
                .child(
                    number_display().value(props.amount).decimals(2).label(copy::NT_AMOUNT()).unit(props.currency)
                )
                .child(
                    hold_button().label(copy::NT_HOLD()).variant(HoldButtonVariant::Confirm).disabled(Prop::bind(move || props.name.with(|n| n.is_empty())))
                        .on_confirm(move || cx.emit(NearbyTransferEvent::Send))
                )
        })
    })
}
