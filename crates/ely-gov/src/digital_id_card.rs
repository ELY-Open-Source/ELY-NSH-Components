//! 2421 DigitalIdCard: an electronic licence: the holder's photo and name, the licence details, a code to scan, and a key to show it full screen. (compose 5fb7f096)

use ely_nsh_base::{ButtonVariant, CardVariant, DescriptionListVariant, ImageVariant, QrCodeVariant, Size, StackVariant, button, card, description_list, image, qr_code, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DigitalIdCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DigitalIdCardProps {
    /// The holder.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The holder's photo.
    #[prop(default)]
    pub photo: Prop<SharedString>,
    /// The licence.
    #[prop(default)]
    pub kind: Prop<SharedString>,
    /// Number, date of birth, issued and valid until.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// What the code encodes.
    #[prop(default)]
    pub code: Prop<SharedString>,
    /// An ink or accent code.
    #[prop(default)]
    pub variant: Prop<DigitalIdCardVariant>,
}

/// The looks of [`DigitalIdCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DigitalIdCardVariant {
    /// An ink code.
    #[default]
    Ink,
    /// An accent code.
    Accent,
}

/// What a [`DigitalIdCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DigitalIdCardEvent {
    /// Show was pressed.
    Show,
}

/// an electronic licence: the holder's photo and name, the licence details, a code to scan, and a key to show it full screen.
#[component]
pub fn DigitalIdCard(props: DigitalIdCardProps, cx: Scope<DigitalIdCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            card().title(props.name).meta(props.kind).variant(CardVariant::Rail)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            image().src(props.photo).alt(copy::DI_PHOTO()).fallback(copy::DI_NO_PHOTO()).ratio(0.75).variant(ImageVariant::Frame)
                        )
                        .child(
                            description_list().title(copy::DI_DETAILS()).terms(split(copy::DI_TERMS())).details(props.details).variant(DescriptionListVariant::Rows)
                        )
                )
                .child(
                    qr_code().value(props.code).label(copy::DI_CODE()).caption(copy::DI_SCAN()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { DigitalIdCardVariant::Ink => QrCodeVariant::Ink, DigitalIdCardVariant::Accent => QrCodeVariant::Accent }))
                )
                .child(
                    button().label(copy::DI_SHOW()).variant(ButtonVariant::Outline).on_press(move || cx.emit(DigitalIdCardEvent::Show))
                )
        })
    })
}
