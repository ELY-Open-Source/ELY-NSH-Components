//! 1532 GuestAccess: a guest's access: the door code to copy, the day it lapses, and a key to revoke it. (compose 7fde77d6)

use ely_nsh_base::{ButtonVariant, MonoReadoutVariant, Size, StackVariant, button, copy_button, date_picker, mono_readout, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GuestAccess`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GuestAccessProps {
    /// The guest's door code.
    #[prop(default)]
    pub code: Prop<SharedString>,
    /// The last day it works, as 2026-12-09.
    #[prop(default)]
    pub until: Prop<SharedString>,
    /// Lcd or framed code.
    #[prop(default)]
    pub variant: Prop<GuestAccessVariant>,
}

/// The looks of [`GuestAccess`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GuestAccessVariant {
    /// An LCD code.
    #[default]
    Lcd,
    /// A framed code.
    Frame,
}

/// What a [`GuestAccess`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GuestAccessEvent {
    /// The last day changed.
    #[args(date)]
    Until(String),
    /// The access was revoked.
    Revoke,
}

/// a guest's access: the door code to copy, the day it lapses, and a key to revoke it.
#[component]
pub fn GuestAccess(props: GuestAccessProps, cx: Scope<GuestAccessEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            mono_readout().label(copy::GA_CODE()).value(props.code).places(6)
                                .variant(Prop::bind(move || match props.variant.get() { GuestAccessVariant::Lcd => MonoReadoutVariant::Lcd, GuestAccessVariant::Frame => MonoReadoutVariant::Frame }))
                        )
                        .child(
                            copy_button().value(props.code).label(copy::GA_COPY()).size(Size::Small)
                        )
                )
                .child(
                    date_picker().label(copy::GA_UNTIL()).value(props.until).keys(split(copy::GA_KEYS())).weekdays(split(copy::GA_WEEKDAYS())).months(split(copy::GA_MONTHS())).size(Size::Small)
                        .on_change(move |d: &String| cx.emit(GuestAccessEvent::Until(d.clone())))
                )
                .child(
                    button().label(copy::GA_REVOKE()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(GuestAccessEvent::Revoke))
                )
        })
    })
}
