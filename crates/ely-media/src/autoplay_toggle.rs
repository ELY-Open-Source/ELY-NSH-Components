//! 1992 AutoplayToggle: what plays next on its own: the autoplay switch, the next video's frame and title, the seconds until it starts, and a cancel key. (compose 91068e5b)

use ely_nsh_base::{ButtonVariant, Size, StackVariant, SwitchVariant, button, label, stack, switch, thumbnail};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AutoplayToggle`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AutoplayToggleProps {
    /// Autoplay is on.
    #[prop(default)]
    pub autoplay: Prop<bool>,
    /// The next video's frame.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The next video.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// Seconds until it starts.
    #[prop(default)]
    pub seconds: Prop<u32>,
    /// A fill or dot switch.
    #[prop(default)]
    pub variant: Prop<AutoplayToggleVariant>,
}

/// The looks of [`AutoplayToggle`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AutoplayToggleVariant {
    /// A fill switch.
    #[default]
    Fill,
    /// A dot switch.
    Dot,
}

/// What a [`AutoplayToggle`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AutoplayToggleEvent {
    /// Autoplay changed.
    #[args(on)]
    Change(bool),
    /// The countdown was cancelled.
    Cancel,
}

/// what plays next on its own: the autoplay switch, the next video's frame and title, the seconds until it starts, and a cancel key.
#[component]
pub fn AutoplayToggle(props: AutoplayToggleProps, cx: Scope<AutoplayToggleEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let auto = signal(props.autoplay.get_untracked());
            effect(move || auto.set(props.autoplay.get()));
            let next = dynamic(move || if auto.get() {
              stack().variant(StackVariant::Row)
                .child(thumbnail().src(props.src.get()).label(props.title.get()).announce(copy::AP_ANNOUNCE()).size(Size::Small))
                .child(stack().variant(StackVariant::Column)
                  .child(label().text(props.title.get()).note(SharedString::from(copy::AP_IN().replace("{n}", &props.seconds.get().to_string()))))
                  .child(button().label(copy::AP_CANCEL()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || { auto.set(false); cx.emit(AutoplayToggleEvent::Cancel) }))).into_element()
            } else { stack().variant(StackVariant::Row).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    switch().label(copy::AP_LABEL()).hint(copy::AP_HINT()).on(copy::AP_ON()).off(copy::AP_OFF()).checked(Prop::bind(move || auto.get()))
                        .variant(Prop::bind(move || match props.variant.get() { AutoplayToggleVariant::Fill => SwitchVariant::Fill, AutoplayToggleVariant::Dot => SwitchVariant::Dot }))
                        .on_change(move |v: &bool| { auto.set(*v); cx.emit(AutoplayToggleEvent::Change(*v)) })
                )
                .child(
                    next
                )
        })
    })
}
