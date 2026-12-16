//! 1818 StreetViewEntry: a way into street view: a picture of the street with its address, a tag for street view, and a key to step in. (compose cd2e5442)

use ely_nsh_base::{IconButtonVariant, IconGlyph, ImageVariant, SilkscreenLabelVariant, StackVariant, icon_button, image, silkscreen_label, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`StreetViewEntry`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StreetViewEntryProps {
    /// A picture of the street.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The address.
    #[prop(default)]
    pub place: Prop<SharedString>,
    /// A plate or frame.
    #[prop(default)]
    pub variant: Prop<StreetViewEntryVariant>,
}

/// The looks of [`StreetViewEntry`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StreetViewEntryVariant {
    /// A plate.
    #[default]
    Plate,
    /// A frame.
    Frame,
}

/// What a [`StreetViewEntry`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StreetViewEntryEvent {
    /// Step in was pressed.
    Open,
}

/// a way into street view: a picture of the street with its address, a tag for street view, and a key to step in.
#[component]
pub fn StreetViewEntry(props: StreetViewEntryProps, cx: Scope<StreetViewEntryEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    image().src(props.src).alt(props.place).caption(props.place).fallback(copy::SV_NO_PICTURE()).ratio(1.78)
                        .variant(Prop::bind(move || match props.variant.get() { StreetViewEntryVariant::Plate => ImageVariant::Plate, StreetViewEntryVariant::Frame => ImageVariant::Frame }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            silkscreen_label().text(copy::SV_TAG()).variant(SilkscreenLabelVariant::Arrow)
                        )
                        .child(
                            icon_button().glyph(IconGlyph::Expand).label(copy::SV_OPEN()).variant(IconButtonVariant::Outline).on_press(move || cx.emit(StreetViewEntryEvent::Open))
                        )
                )
        })
    })
}
