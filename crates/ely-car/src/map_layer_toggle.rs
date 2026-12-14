//! 1650 MapLayerToggle: which layers show on the map, a chip for each that latches. (compose eaaaed5c)

use ely_nsh_base::{ChipSelectVariant, chip_select};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MapLayerToggle`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MapLayerToggleProps {
    /// The layers shown.
    #[prop(default)]
    pub value: Prop<Vec<SharedString>>,
    /// Outline or accent chips.
    #[prop(default)]
    pub variant: Prop<MapLayerToggleVariant>,
}

/// The looks of [`MapLayerToggle`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MapLayerToggleVariant {
    /// Outline chips.
    #[default]
    Outline,
    /// Accent chips.
    Accent,
}

/// What a [`MapLayerToggle`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MapLayerToggleEvent {
    /// The layers shown changed.
    #[args(layers)]
    Change(Vec<String>),
}

/// which layers show on the map, a chip for each that latches.
#[component]
pub fn MapLayerToggle(props: MapLayerToggleProps, cx: Scope<MapLayerToggleEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            chip_select().label(copy::ML_LABEL()).items(split(copy::ML_LAYERS())).value(props.value)
                .variant(Prop::bind(move || match props.variant.get() { MapLayerToggleVariant::Outline => ChipSelectVariant::Outline, MapLayerToggleVariant::Accent => ChipSelectVariant::Accent }))
                .on_change(move |v: &Vec<String>| cx.emit(MapLayerToggleEvent::Change(v.clone())))
        })
    })
}
