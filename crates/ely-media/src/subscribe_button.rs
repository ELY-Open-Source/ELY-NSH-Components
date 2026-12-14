//! 1979 SubscribeButton: subscribing to a channel: a key that fills once subscribed, and beside it a bell list for how often to hear of new videos. (compose 91068e5b)

use ely_nsh_base::{DropdownMenuVariant, Size, StackVariant, ToggleButtonVariant, dropdown_menu, stack, toggle_button};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SubscribeButton`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SubscribeButtonProps {
    /// Subscribed.
    #[prop(default)]
    pub subscribed: Prop<bool>,
    /// How often to hear: 0 all, 1 some, 2 none.
    #[prop(default)]
    pub bell: Prop<u32>,
    /// An ink or accent fill.
    #[prop(default)]
    pub variant: Prop<SubscribeButtonVariant>,
    /// The key height.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`SubscribeButton`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SubscribeButtonVariant {
    /// An ink fill.
    #[default]
    Ink,
    /// An accent fill.
    Accent,
}

/// What a [`SubscribeButton`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SubscribeButtonEvent {
    /// The subscription changed.
    #[args(subscribed)]
    Subscribe(bool),
    /// The bell changed.
    #[args(bell)]
    Bell(u32),
}

/// subscribing to a channel: a key that fills once subscribed, and beside it a bell list for how often to hear of new videos.
#[component]
pub fn SubscribeButton(props: SubscribeButtonProps, cx: Scope<SubscribeButtonEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let on = signal(props.subscribed.get_untracked());
            effect(move || on.set(props.subscribed.get()));
            let bell = signal(props.bell.get_untracked());
            effect(move || bell.set(props.bell.get()));
            let bells = dynamic(move || if on.get() {
              dropdown_menu().label(copy::SB_BELL()).trigger(split(copy::SB_BELLS()).get(bell.get() as usize).cloned().unwrap_or_default()).items(split(copy::SB_BELLS())).value(bell.get()).checked(copy::SB_CHECKED()).variant(DropdownMenuVariant::Quiet).size(props.size.get())
                .on_change(move |i: &u32| { bell.set(*i); cx.emit(SubscribeButtonEvent::Bell(*i)) }).into_element()
            } else { stack().variant(StackVariant::Row).into_element() });
            stack().variant(StackVariant::Row)
                .child(
                    toggle_button().pressed(Prop::bind(move || on.get())).size(props.size)
                        .label(Prop::bind(move || SharedString::from(if on.get() { copy::SB_SUBSCRIBED() } else { copy::SB_SUBSCRIBE() })))
                        .variant(Prop::bind(move || match props.variant.get() { SubscribeButtonVariant::Ink => ToggleButtonVariant::Ink, SubscribeButtonVariant::Accent => ToggleButtonVariant::Accent }))
                        .on_change(move |v: &bool| { on.set(*v); cx.emit(SubscribeButtonEvent::Subscribe(*v)) })
                )
                .child(
                    bells
                )
        })
    })
}
