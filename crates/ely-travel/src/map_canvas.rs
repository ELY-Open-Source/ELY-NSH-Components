//! 1805 MapCanvas: the map itself: a tile held at its ratio under crop marks, the centre's coordinates, and a stepper for the zoom level. (compose cd2e5442)

use ely_nsh_base::{AspectRatioVariant, CodeVariant, ImageVariant, NumberFieldVariant, NumberRange, Size, StackVariant, aspect_ratio, code, image, number_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MapCanvas`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MapCanvasProps {
    /// The map tile.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The centre's coordinates, as shown.
    #[prop(default)]
    pub coords: Prop<SharedString>,
    /// The zoom level, 1 to 20.
    #[prop(default)]
    pub zoom: Prop<f64>,
    /// A framed or plain box.
    #[prop(default)]
    pub variant: Prop<MapCanvasVariant>,
}

/// The looks of [`MapCanvas`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MapCanvasVariant {
    /// A framed box.
    #[default]
    Frame,
    /// A plain box.
    Plain,
}

/// What a [`MapCanvas`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MapCanvasEvent {
    /// The zoom changed.
    #[args(level)]
    Zoom(f64),
}

/// the map itself: a tile held at its ratio under crop marks, the centre's coordinates, and a stepper for the zoom level.
#[component]
pub fn MapCanvas(props: MapCanvasProps, cx: Scope<MapCanvasEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    aspect_ratio().ratio(1.5).label(copy::MC_LABEL())
                        .variant(Prop::bind(move || match props.variant.get() { MapCanvasVariant::Frame => AspectRatioVariant::Frame, MapCanvasVariant::Plain => AspectRatioVariant::Plain }))
                        .child(
                            image().src(props.src).alt(copy::MC_ALT()).fallback(copy::MC_NO_TILE()).ratio(1.5).variant(ImageVariant::Bleed)
                        )
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            code().text(props.coords).variant(CodeVariant::Muted)
                        )
                        .child(
                            number_field().label(copy::MC_ZOOM()).value(props.zoom).range(NumberRange::new(1.0, 20.0, 1.0)).units(split(copy::MC_LEVEL())).variant(NumberFieldVariant::Stepper).size(Size::Small)
                                .on_change(move |v: &f64| cx.emit(MapCanvasEvent::Zoom(*v)))
                        )
                )
        })
    })
}
