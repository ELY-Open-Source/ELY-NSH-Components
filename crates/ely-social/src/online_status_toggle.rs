//! 1954 OnlineStatusToggle: whether others see you online: a switch, who may see it, and a preview of the lamp and last-seen line they get. (compose 514165b9)

use ely_nsh_base::{CaptionVariant, SegmentedControlVariant, Size, StackVariant, StatusDotVariant, caption, power_toggle, segmented_control, stack, status_dot};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`OnlineStatusToggle`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct OnlineStatusToggleProps {
    /// Your online status is shown.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// 0 everyone, 1 contacts, 2 nobody.
    #[prop(default)]
    pub audience: Prop<u32>,
    /// Outline or solid segments.
    #[prop(default)]
    pub variant: Prop<OnlineStatusToggleVariant>,
}

/// The looks of [`OnlineStatusToggle`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OnlineStatusToggleVariant {
    /// Outline segments.
    #[default]
    Outline,
    /// Solid segments.
    Solid,
}

/// What a [`OnlineStatusToggle`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OnlineStatusToggleEvent {
    /// The status was shown or hidden.
    #[args(on)]
    Change(bool),
    /// Who may see it changed.
    #[args(audience)]
    Audience(u32),
}

/// whether others see you online: a switch, who may see it, and a preview of the lamp and last-seen line they get.
#[component]
pub fn OnlineStatusToggle(props: OnlineStatusToggleProps, cx: Scope<OnlineStatusToggleEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let on = signal(props.checked.get_untracked());
            effect(move || on.set(props.checked.get()));
            stack().variant(StackVariant::Column)
                .child(
                    power_toggle().label(copy::OS_LABEL()).on(copy::OS_ON()).off(copy::OS_OFF()).checked(on)
                        .on_change(move |v: &bool| { on.set(*v); cx.emit(OnlineStatusToggleEvent::Change(*v)) })
                )
                .child(
                    segmented_control().label(copy::OS_WHO()).items(split(copy::OS_AUDIENCES())).value(props.audience).disabled(Prop::bind(move || !on.get())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { OnlineStatusToggleVariant::Outline => SegmentedControlVariant::Outline, OnlineStatusToggleVariant::Solid => SegmentedControlVariant::Solid }))
                        .on_change(move |i: &u32| cx.emit(OnlineStatusToggleEvent::Audience(*i)))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            caption().text(copy::OS_PREVIEW()).variant(CaptionVariant::Figure)
                        )
                        .child(
                            status_dot().size(Size::Small)
                                .label(Prop::bind(move || SharedString::from(if on.get() { copy::OS_ONLINE() } else { copy::OS_HIDDEN() })))
                                .variant(Prop::bind(move || if on.get() { StatusDotVariant::Online } else { StatusDotVariant::Offline }))
                        )
                )
        })
    })
}
