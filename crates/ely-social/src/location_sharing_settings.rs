//! 1952 LocationSharingSettings: when the app may know where you are, whether it is exact, and the people you share a live location with until a set time, each with a stop key. (compose 514165b9)

use ely_nsh_base::{AvatarVariant, ButtonVariant, CaptionVariant, HeadingVariant, RadioGroupVariant, Size, StackVariant, SwitchVariant, avatar, button, caption, heading, label, radio_group, stack, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LocationSharingSettings`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LocationSharingSettingsProps {
    /// 0 never, 1 while using the app, 2 always.
    #[prop(default)]
    pub mode: Prop<u32>,
    /// Who sees your live location.
    #[prop(default)]
    pub people: Prop<Vec<SharedString>>,
    /// Until when each sees it.
    #[prop(default)]
    pub until: Prop<Vec<SharedString>>,
    /// A list or cards.
    #[prop(default)]
    pub variant: Prop<LocationSharingSettingsVariant>,
}

/// The looks of [`LocationSharingSettings`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LocationSharingSettingsVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`LocationSharingSettings`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LocationSharingSettingsEvent {
    /// When the app may know changed.
    #[args(mode)]
    Mode(u32),
    /// Exact location was turned on or off.
    #[args(precise)]
    Precise(bool),
    /// Sharing with a person stopped.
    #[args(person)]
    Stop(u32),
}

/// when the app may know where you are, whether it is exact, and the people you share a live location with until a set time, each with a stop key.
#[component]
pub fn LocationSharingSettings(props: LocationSharingSettingsProps, cx: Scope<LocationSharingSettingsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let shares = dynamic(move || if props.people.with(|p| p.is_empty()) { caption().text(copy::LS_NOBODY()).variant(CaptionVariant::Note).into_element() } else {
              stack().variant(StackVariant::Column).children(props.people.get().into_iter().enumerate().map(move |(i, n)| stack().variant(StackVariant::Row)
                .child(avatar().name(n.clone()).variant(AvatarVariant::Round).size(Size::Small))
                .child(label().text(n).note(SharedString::from(copy::LS_UNTIL().replace("{time}", &props.until.with(|u| u.get(i).cloned().unwrap_or_default())))))
                .child(button().label(copy::LS_STOP()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(LocationSharingSettingsEvent::Stop(i as u32)))))).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    radio_group().label(copy::LS_MODE()).items(split(copy::LS_MODES())).hints(split(copy::LS_MODE_HINTS())).value(props.mode)
                        .variant(Prop::bind(move || match props.variant.get() { LocationSharingSettingsVariant::List => RadioGroupVariant::List, LocationSharingSettingsVariant::Card => RadioGroupVariant::Card }))
                        .on_change(move |i: &u32| cx.emit(LocationSharingSettingsEvent::Mode(*i)))
                )
                .child(
                    switch().label(copy::LS_PRECISE()).hint(copy::LS_PRECISE_HINT()).on(copy::LS_ON()).off(copy::LS_OFF()).checked(true).variant(SwitchVariant::Dot)
                        .on_change(move |v: &bool| cx.emit(LocationSharingSettingsEvent::Precise(*v)))
                )
                .child(
                    heading().text(copy::LS_LIVE()).variant(HeadingVariant::Section)
                )
                .child(
                    shares
                )
        })
    })
}
