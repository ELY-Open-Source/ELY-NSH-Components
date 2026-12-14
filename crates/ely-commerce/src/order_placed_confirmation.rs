//! 0644 OrderPlacedConfirmation: the order is in: a check, the order number in a window with a copy key, when it arrives and where the receipt went, then track or keep shopping. (compose bb3b4726)

use ely_nsh_base::{ButtonVariant, CopyButtonVariant, IconGlyph, IconVariant, MonoReadoutVariant, PanelVariant, Size, StackVariant, TextVariant, button, copy_button, icon, mono_readout, panel, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`OrderPlacedConfirmation`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct OrderPlacedConfirmationProps {
    /// The order number.
    #[prop(default)]
    pub order: Prop<SharedString>,
    /// Where the receipt went.
    #[prop(default)]
    pub email: Prop<SharedString>,
    /// When it arrives, as the caller writes it.
    #[prop(default)]
    pub arrives: Prop<SharedString>,
    /// A ruled or ink panel.
    #[prop(default)]
    pub variant: Prop<OrderPlacedConfirmationVariant>,
}

/// The looks of [`OrderPlacedConfirmation`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OrderPlacedConfirmationVariant {
    /// A ruled panel.
    #[default]
    Ruled,
    /// An inverted panel.
    Ink,
}

/// What a [`OrderPlacedConfirmation`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OrderPlacedConfirmationEvent {
    /// Tracking was asked for.
    Track,
    /// Shopping went on.
    Continue,
}

/// the order is in: a check, the order number in a window with a copy key, when it arrives and where the receipt went, then track or keep shopping.
#[component]
pub fn OrderPlacedConfirmation(props: OrderPlacedConfirmationProps, cx: Scope<OrderPlacedConfirmationEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            panel().title(copy::OP_TITLE())
                .variant(Prop::bind(move || match props.variant.get() { OrderPlacedConfirmationVariant::Ruled => PanelVariant::Ruled, OrderPlacedConfirmationVariant::Ink => PanelVariant::Ink }))
                .child(
                    icon().glyph(IconGlyph::Check).label(Some(SharedString::from(copy::OP_DONE()))).variant(IconVariant::Accent).size(Size::Large)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            mono_readout().label(copy::OP_NUMBER()).value(props.order).variant(MonoReadoutVariant::Frame)
                        )
                        .child(
                            copy_button().value(props.order).label(copy::OP_COPY()).variant(CopyButtonVariant::Quiet)
                        )
                )
                .child(
                    text().variant(TextVariant::Body).text(Prop::bind(move || SharedString::from(copy::OP_ARRIVES().replace("{when}", &props.arrives.get()))))
                )
                .child(
                    text().variant(TextVariant::Muted).text(Prop::bind(move || SharedString::from(copy::OP_RECEIPT().replace("{email}", &props.email.get()))))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::OP_TRACK()).variant(ButtonVariant::Primary).on_press(move || cx.emit(OrderPlacedConfirmationEvent::Track))
                        )
                        .child(
                            button().label(copy::OP_CONTINUE()).variant(ButtonVariant::Outline).on_press(move || cx.emit(OrderPlacedConfirmationEvent::Continue))
                        )
                )
        })
    })
}
