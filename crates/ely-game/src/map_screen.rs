//! 2125 MapScreen: the world map: the map itself, the layers to show such as quests, traders and fast travel, the places to travel to, and a key to travel there. (compose d6285785)

use ely_nsh_base::{ButtonVariant, HeadingVariant, ImageVariant, ListVariant, Size, StackVariant, button, chip_select, heading, image, list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MapScreen`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MapScreenProps {
    /// The map picture.
    #[prop(default)]
    pub map: Prop<SharedString>,
    /// The region shown.
    #[prop(default)]
    pub region: Prop<SharedString>,
    /// The places to travel to.
    #[prop(default)]
    pub places: Prop<Vec<SharedString>>,
    /// How far each is.
    #[prop(default)]
    pub distances: Prop<Vec<SharedString>>,
    /// A plate or frame.
    #[prop(default)]
    pub variant: Prop<MapScreenVariant>,
}

/// The looks of [`MapScreen`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MapScreenVariant {
    /// A plate.
    #[default]
    Plate,
    /// A frame.
    Frame,
}

/// What a [`MapScreen`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MapScreenEvent {
    /// Travel was asked for.
    #[args(place)]
    Travel(u32),
    /// The layers changed.
    #[args(layers)]
    Layers(Vec<String>),
}

/// the world map: the map itself, the layers to show such as quests, traders and fast travel, the places to travel to, and a key to travel there.
#[component]
pub fn MapScreen(props: MapScreenProps, cx: Scope<MapScreenEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = signal(u32::MAX);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.region).variant(HeadingVariant::Title)
                )
                .child(
                    image().src(props.map).alt(props.region).fallback(copy::MP_NO_MAP()).ratio(1.4)
                        .variant(Prop::bind(move || match props.variant.get() { MapScreenVariant::Plate => ImageVariant::Plate, MapScreenVariant::Frame => ImageVariant::Frame }))
                )
                .child(
                    chip_select().label(copy::MP_LAYERS()).items(split(copy::MP_LAYER_NAMES())).size(Size::Small).on_change(move |v: &Vec<String>| cx.emit(MapScreenEvent::Layers(v.clone())))
                )
                .child(
                    list().label(copy::MP_PLACES()).items(props.places).descriptions(props.distances).variant(ListVariant::Index).size(Size::Small).on_select(move |i: &u32| at.set(*i))
                )
                .child(
                    button().label(copy::MP_TRAVEL()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || at.get() == u32::MAX)).on_press(move || cx.emit(MapScreenEvent::Travel(at.get_untracked())))
                )
        })
    })
}
