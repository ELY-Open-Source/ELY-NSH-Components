//! 1942 SafetyNumber: the safety number two people compare: a code to scan, the sixty digits in twelve groups of five, a verified switch and a scan key. (compose 514165b9)

use ely_nsh_base::{ButtonVariant, CaptionVariant, CodeVariant, QrCodeVariant, Size, StackVariant, SwitchVariant, button, caption, code, qr_code, stack, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SafetyNumber`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SafetyNumberProps {
    /// Who the number is shared with.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The sixty digits.
    #[prop(default)]
    pub number: Prop<SharedString>,
    /// It has been checked.
    #[prop(default)]
    pub verified: Prop<bool>,
    /// An ink or accent code.
    #[prop(default)]
    pub variant: Prop<SafetyNumberVariant>,
}

/// The looks of [`SafetyNumber`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SafetyNumberVariant {
    /// An ink code.
    #[default]
    Ink,
    /// An accent code.
    Accent,
}

/// What a [`SafetyNumber`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SafetyNumberEvent {
    /// It was marked checked or not.
    #[args(verified)]
    Verify(bool),
    /// The scan key was pressed.
    Scan,
}

/// the safety number two people compare: a code to scan, the sixty digits in twelve groups of five, a verified switch and a scan key.
#[component]
pub fn SafetyNumber(props: SafetyNumberProps, cx: Scope<SafetyNumberEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let groups = dynamic(move || stack().variant(StackVariant::Grid).columns(4u16).children(props.number.with(|n| n.chars().filter(|c| c.is_ascii_digit()).collect::<Vec<_>>().chunks(5).map(|g| g.iter().collect::<String>()).collect::<Vec<_>>()).into_iter().map(|g| code().text(SharedString::from(g)).variant(CodeVariant::Ink))).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    caption().variant(CaptionVariant::Figure).text(Prop::bind(move || SharedString::from(copy::SN_WITH().replace("{name}", &props.name.get()))))
                )
                .child(
                    qr_code().value(props.number).label(copy::SN_SAY()).caption(copy::SN_SCAN_HINT()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { SafetyNumberVariant::Ink => QrCodeVariant::Ink, SafetyNumberVariant::Accent => QrCodeVariant::Accent }))
                )
                .child(
                    groups
                )
                .child(
                    switch().label(copy::SN_VERIFIED()).hint(copy::SN_VERIFIED_HINT()).on(copy::SN_YES()).off(copy::SN_NO()).checked(props.verified).variant(SwitchVariant::Fill)
                        .on_change(move |v: &bool| cx.emit(SafetyNumberEvent::Verify(*v)))
                )
                .child(
                    button().label(copy::SN_SCAN()).variant(ButtonVariant::Outline).on_press(move || cx.emit(SafetyNumberEvent::Scan))
                )
        })
    })
}
