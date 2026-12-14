//! 1953 ReadReceiptToggle: whether others see that you have read their messages: a switch over a sample of two messages showing the ticks it gives, and what you give up. (compose 514165b9)

use ely_nsh_base::{CaptionVariant, MessageBubbleVariant, Size, StackVariant, SwitchVariant, caption, message_bubble, stack, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ReadReceiptToggle`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ReadReceiptToggleProps {
    /// Read receipts are sent.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// A filled or dot switch.
    #[prop(default)]
    pub variant: Prop<ReadReceiptToggleVariant>,
}

/// The looks of [`ReadReceiptToggle`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ReadReceiptToggleVariant {
    /// A filled switch.
    #[default]
    Fill,
    /// A dot switch.
    Dot,
}

/// What a [`ReadReceiptToggle`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ReadReceiptToggleEvent {
    /// Read receipts were turned on or off.
    #[args(on)]
    Change(bool),
}

/// whether others see that you have read their messages: a switch over a sample of two messages showing the ticks it gives, and what you give up.
#[component]
pub fn ReadReceiptToggle(props: ReadReceiptToggleProps, cx: Scope<ReadReceiptToggleEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let on = signal(props.checked.get_untracked());
            effect(move || on.set(props.checked.get()));
            stack().variant(StackVariant::Column)
                .child(
                    switch().label(copy::RT_LABEL()).on(copy::RT_ON()).off(copy::RT_OFF()).checked(on)
                        .variant(Prop::bind(move || match props.variant.get() { ReadReceiptToggleVariant::Fill => SwitchVariant::Fill, ReadReceiptToggleVariant::Dot => SwitchVariant::Dot }))
                        .on_change(move |v: &bool| { on.set(*v); cx.emit(ReadReceiptToggleEvent::Change(*v)) })
                )
                .child(
                    message_bubble().text(copy::RT_SAMPLE_IN()).author(copy::RT_SAMPLE_WHO()).variant(MessageBubbleVariant::Incoming).size(Size::Small)
                )
                .child(
                    message_bubble().text(copy::RT_SAMPLE_OUT()).statuses(split(copy::RT_STATUSES())).status(Prop::bind(move || if on.get() { 3 } else { 2 })).variant(MessageBubbleVariant::Outgoing).size(Size::Small)
                )
                .child(
                    caption().text(copy::RT_NOTE()).variant(CaptionVariant::Note)
                )
        })
    })
}
