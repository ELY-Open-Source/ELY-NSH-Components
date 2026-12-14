//! 1881 ProfileHeader: the top of a profile: the cover picture, the avatar set large, the name and handle, a verified stamp, and follow and message keys. (compose 514165b9)

use ely_nsh_base::{AvatarVariant, BadgeVariant, ButtonVariant, CaptionVariant, HeadingVariant, IconButtonVariant, IconGlyph, ImageVariant, Size, StackVariant, avatar, badge, button, caption, heading, icon_button, image, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ProfileHeader`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ProfileHeaderProps {
    /// The person's name.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Their handle.
    #[prop(default)]
    pub handle: Prop<SharedString>,
    /// Their photo; empty shows initials.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The cover picture.
    #[prop(default)]
    pub cover: Prop<SharedString>,
    /// Their identity is confirmed.
    #[prop(default)]
    pub verified: Prop<bool>,
    /// A bleeding or plated cover.
    #[prop(default)]
    pub variant: Prop<ProfileHeaderVariant>,
}

/// The looks of [`ProfileHeader`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ProfileHeaderVariant {
    /// A bleeding cover.
    #[default]
    Bleed,
    /// A plated cover.
    Plate,
}

/// What a [`ProfileHeader`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ProfileHeaderEvent {
    /// The follow key was pressed.
    Follow,
    /// The message key was pressed.
    Message,
}

/// the top of a profile: the cover picture, the avatar set large, the name and handle, a verified stamp, and follow and message keys.
#[component]
pub fn ProfileHeader(props: ProfileHeaderProps, cx: Scope<ProfileHeaderEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let stamp = dynamic(move || if props.verified.get() { badge().label(copy::PH_VERIFIED()).announce(copy::PH_VERIFIED_SAY()).variant(BadgeVariant::Accent).size(Size::Small).into_element() } else { caption().text(copy::PH_UNVERIFIED()).variant(CaptionVariant::Note).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    image().src(props.cover).alt(copy::PH_COVER()).fallback(copy::PH_NO_COVER()).ratio(3.0)
                        .variant(Prop::bind(move || match props.variant.get() { ProfileHeaderVariant::Bleed => ImageVariant::Bleed, ProfileHeaderVariant::Plate => ImageVariant::Plate }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            avatar().name(props.name).src(props.src).variant(AvatarVariant::Square).size(Size::Large)
                        )
                        .child(
                            stack().variant(StackVariant::Column)
                                .child(
                                    heading().text(props.name).variant(HeadingVariant::Title)
                                )
                                .child(
                                    caption().text(props.handle).variant(CaptionVariant::Note)
                                )
                                .child(
                                    stamp
                                )
                        )
                        .child(
                            button().label(copy::PH_FOLLOW()).variant(ButtonVariant::Primary).on_press(move || cx.emit(ProfileHeaderEvent::Follow))
                        )
                        .child(
                            icon_button().glyph(IconGlyph::Chat).label(copy::PH_MESSAGE()).variant(IconButtonVariant::Outline).on_press(move || cx.emit(ProfileHeaderEvent::Message))
                        )
                )
        })
    })
}
