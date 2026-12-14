//! 0637 GiftOptions: sending it as a gift: a switch that opens a message box, a wrap choice and a tick to leave prices off the slip. (compose bb3b4726)

use ely_nsh_base::{PanelVariant, StackVariant, SwitchVariant, TextAreaVariant, checkbox, panel, radio_group, stack, switch, text_area};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GiftOptions`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GiftOptionsProps {
    /// The wraps on offer.
    #[prop(default)]
    pub wraps: Prop<Vec<SharedString>>,
    /// What each wrap costs.
    #[prop(default)]
    pub costs: Prop<Vec<SharedString>>,
    /// The longest the message may be.
    #[prop(default)]
    pub max: Prop<u32>,
    /// A filled or dot switch.
    #[prop(default)]
    pub variant: Prop<GiftOptionsVariant>,
}

/// The looks of [`GiftOptions`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GiftOptionsVariant {
    /// A filled switch.
    #[default]
    Fill,
    /// A dot switch.
    Dot,
}

/// What a [`GiftOptions`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GiftOptionsEvent {
    /// The gift choices changed: on, message, wrap, hide prices.
    #[args(gift)]
    Change(Vec<String>),
}

/// sending it as a gift: a switch that opens a message box, a wrap choice and a tick to leave prices off the slip.
#[component]
pub fn GiftOptions(props: GiftOptionsProps, cx: Scope<GiftOptionsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let on = signal(false);
            let message = signal(String::new());
            let wrap = signal(0u32);
            let hide = signal(true);
            let tell = move || cx.emit(GiftOptionsEvent::Change(vec![on.get().to_string(), message.get(), wrap.get().to_string(), hide.get().to_string()]));
            let more = dynamic(move || if !on.get() { stack().into_element() } else {
                stack().variant(StackVariant::Column)
                    .child(text_area().label(copy::GO_MESSAGE()).placeholder(copy::GO_MESSAGE_HINT()).max(props.max.get()).variant(TextAreaVariant::Grow).on_change(move |v: &String| { message.set(v.clone()); tell() }))
                    .child(radio_group().label(copy::GO_WRAP()).items(props.wraps.get()).meta(props.costs.get()).value(wrap.get()).on_change(move |i: &u32| { wrap.set(*i); tell() }))
                    .child(checkbox().label(copy::GO_HIDE()).checked(hide.get()).on_change(move |v: &bool| { hide.set(*v); tell() }))
                    .into_element()
            });
            panel().title(copy::GO_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    switch().label(copy::GO_SWITCH()).hint(copy::GO_SWITCH_HINT()).on(copy::GO_ON()).off(copy::GO_OFF()).checked(Prop::bind(move || on.get()))
                        .variant(Prop::bind(move || match props.variant.get() { GiftOptionsVariant::Fill => SwitchVariant::Fill, GiftOptionsVariant::Dot => SwitchVariant::Dot }))
                        .on_change(move |v: &bool| { on.set(*v); tell() })
                )
                .child(
                    more
                )
        })
    })
}
