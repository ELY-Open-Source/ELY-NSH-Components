//! 1851 LocationMessage: a place sent in a chat: a map tile under crop marks, the place's name and address, and keys to open directions or copy it. (compose 514165b9)

use ely_nsh_base::{AspectRatioVariant, BadgeVariant, ButtonVariant, CopyButtonVariant, HeadingVariant, ImageVariant, Size, StackVariant, TextVariant, aspect_ratio, badge, button, copy_button, heading, image, spacer, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LocationMessage`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LocationMessageProps {
    /// The map tile.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The place's name.
    #[prop(default)]
    pub place: Prop<SharedString>,
    /// Its address.
    #[prop(default)]
    pub address: Prop<SharedString>,
    /// How long a live location lasts; empty for a fixed pin.
    #[prop(default)]
    pub live: Prop<SharedString>,
    /// A framed or plain tile.
    #[prop(default)]
    pub variant: Prop<LocationMessageVariant>,
}

/// The looks of [`LocationMessage`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LocationMessageVariant {
    /// A framed tile.
    #[default]
    Frame,
    /// A plain tile.
    Plain,
}

/// What a [`LocationMessage`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LocationMessageEvent {
    /// The directions key was pressed.
    Directions,
}

/// a place sent in a chat: a map tile under crop marks, the place's name and address, and keys to open directions or copy it.
#[component]
pub fn LocationMessage(props: LocationMessageProps, cx: Scope<LocationMessageEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let shown = dynamic(move || if props.live.with(|l| l.is_empty()) { spacer().into_element() } else { badge().label(SharedString::from(copy::LM_LIVE().replace("{time}", &props.live.get()))).variant(BadgeVariant::Live).size(Size::Small).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    aspect_ratio().ratio(1.6).label(copy::LM_MAP())
                        .variant(Prop::bind(move || match props.variant.get() { LocationMessageVariant::Frame => AspectRatioVariant::Frame, LocationMessageVariant::Plain => AspectRatioVariant::Plain }))
                        .child(
                            image().src(props.src).alt(copy::LM_ALT()).fallback(copy::LM_NO_MAP()).ratio(1.6).variant(ImageVariant::Bleed)
                        )
                )
                .child(
                    heading().text(props.place).variant(HeadingVariant::Section)
                )
                .child(
                    text().text(props.address).variant(TextVariant::Muted)
                )
                .child(
                    shown
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::LM_DIRECTIONS()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(LocationMessageEvent::Directions))
                        )
                        .child(
                            copy_button().value(props.address).label(copy::LM_COPY()).variant(CopyButtonVariant::Quiet).size(Size::Small)
                        )
                )
        })
    })
}
