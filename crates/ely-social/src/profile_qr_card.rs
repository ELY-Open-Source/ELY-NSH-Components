//! 1893 ProfileQrCard: a card to be scanned: the profile's QR code printing in, the avatar, name and handle, the link with its copy key, and a share key. (compose 514165b9)

use ely_nsh_base::{AvatarVariant, ButtonVariant, CodeVariant, CopyButtonVariant, PanelVariant, QrCodeVariant, Size, StackVariant, avatar, button, code, copy_button, label, panel, qr_code, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ProfileQrCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ProfileQrCardProps {
    /// The person's name.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Their handle.
    #[prop(default)]
    pub handle: Prop<SharedString>,
    /// The profile's link.
    #[prop(default)]
    pub url: Prop<SharedString>,
    /// An ink or accent code.
    #[prop(default)]
    pub variant: Prop<ProfileQrCardVariant>,
}

/// The looks of [`ProfileQrCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ProfileQrCardVariant {
    /// An ink code.
    #[default]
    Ink,
    /// An accent code.
    Accent,
}

/// What a [`ProfileQrCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ProfileQrCardEvent {
    /// The share key was pressed.
    Share,
}

/// a card to be scanned: the profile's QR code printing in, the avatar, name and handle, the link with its copy key, and a share key.
#[component]
pub fn ProfileQrCard(props: ProfileQrCardProps, cx: Scope<ProfileQrCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            panel().title(copy::PQ_TITLE()).variant(PanelVariant::Ink)
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            qr_code().value(props.url).label(copy::PQ_SAY()).caption(copy::PQ_SCAN())
                                .variant(Prop::bind(move || match props.variant.get() { ProfileQrCardVariant::Ink => QrCodeVariant::Ink, ProfileQrCardVariant::Accent => QrCodeVariant::Accent }))
                        )
                        .child(
                            stack().variant(StackVariant::Row)
                                .child(
                                    avatar().name(props.name).variant(AvatarVariant::Ink).size(Size::Small)
                                )
                                .child(
                                    label().text(props.name).note(props.handle)
                                )
                        )
                        .child(
                            stack().variant(StackVariant::Row)
                                .child(
                                    code().text(props.url).variant(CodeVariant::Ink)
                                )
                                .child(
                                    copy_button().value(props.url).label(copy::PQ_COPY()).variant(CopyButtonVariant::Outline).size(Size::Small)
                                )
                        )
                        .child(
                            button().label(copy::PQ_SHARE()).variant(ButtonVariant::Primary).on_press(move || cx.emit(ProfileQrCardEvent::Share))
                        )
                )
        })
    })
}
