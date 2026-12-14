//! 1634 MapView: the map around the car as a grid of tiles shaded by traffic, keys to zoom out and in, and north up or heading up. (compose eaaaed5c)

use ely_nsh_base::{FrameVariant, HeatmapVariant, Size, StackVariant, button_group, frame, heatmap, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MapView`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MapViewProps {
    /// The tile rows, north first.
    #[prop(default)]
    pub rows: Prop<Vec<SharedString>>,
    /// The tile columns, west first.
    #[prop(default)]
    pub columns: Prop<Vec<SharedString>>,
    /// The traffic in each tile, one list per row.
    #[prop(default)]
    pub traffic: Prop<Vec<Vec<f64>>>,
    /// 0 north up, 1 heading up.
    #[prop(default)]
    pub orient: Prop<u32>,
    /// Cell or dot tiles.
    #[prop(default)]
    pub variant: Prop<MapViewVariant>,
}

/// The looks of [`MapView`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MapViewVariant {
    /// Cell tiles.
    #[default]
    Cells,
    /// Dot tiles.
    Dots,
}

/// What a [`MapView`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MapViewEvent {
    /// 0 zoom out, 1 zoom in.
    #[args(step)]
    Zoom(u32),
    /// The orientation was changed.
    #[args(orient)]
    Orient(u32),
    /// A tile was picked.
    #[args(tile)]
    Pick(u32),
}

/// the map around the car as a grid of tiles shaded by traffic, keys to zoom out and in, and north up or heading up.
#[component]
pub fn MapView(props: MapViewProps, cx: Scope<MapViewEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            frame().tag(copy::MV_TAG()).variant(FrameVariant::Ruler)
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            heatmap().label(copy::MV_LABEL()).rows(props.rows).columns(props.columns).values(props.traffic).legend(split(copy::MV_LEGEND()))
                                .variant(Prop::bind(move || match props.variant.get() { MapViewVariant::Cells => HeatmapVariant::Cells, MapViewVariant::Dots => HeatmapVariant::Dots }))
                                .on_select(move |i: &u32| cx.emit(MapViewEvent::Pick(*i)))
                        )
                        .child(
                            stack().variant(StackVariant::Row)
                                .child(
                                    button_group().label(copy::MV_ZOOM()).items(split(copy::MV_STEPS())).size(Size::Small).on_press(move |i: &u32| cx.emit(MapViewEvent::Zoom(*i)))
                                )
                                .child(
                                    segmented_control().label(copy::MV_ORIENT()).items(split(copy::MV_ORIENTS())).value(props.orient).size(Size::Small).on_change(move |i: &u32| cx.emit(MapViewEvent::Orient(*i)))
                                )
                        )
                )
        })
    })
}
