//! 1806 MapControls: the map's tools on one bar: zoom in and out, north, layers and full screen in groups, over a row of lamps for the zoom level. (compose cd2e5442)

use ely_nsh_base::{IconGlyph, LedBarVariant, Size, StackVariant, ToolbarVariant, led_bar, stack, toolbar};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MapControls`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MapControlsProps {
    /// The zoom level, 0 to 1.
    #[prop(default)]
    pub zoom: Prop<f32>,
    /// A bar or keys.
    #[prop(default)]
    pub variant: Prop<MapControlsVariant>,
}

/// The looks of [`MapControls`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MapControlsVariant {
    /// A bar.
    #[default]
    Bar,
    /// Keys.
    Keys,
}

/// What a [`MapControls`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MapControlsEvent {
    /// A tool was pressed: 0 zoom in, 1 zoom out, 2 north, 3 layers, 4 full screen.
    #[args(tool)]
    Use(u32),
}

/// the map's tools on one bar: zoom in and out, north, layers and full screen in groups, over a row of lamps for the zoom level.
#[component]
pub fn MapControls(props: MapControlsProps, cx: Scope<MapControlsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    toolbar().label(copy::MO_LABEL()).tools(split(copy::MO_TOOLS())).glyphs(vec![IconGlyph::Plus, IconGlyph::Minus, IconGlyph::ArrowUpRight, IconGlyph::Grid, IconGlyph::Expand]).groups(split(copy::MO_GROUPS())).members(vec![0, 0, 1, 1, 1]).more(copy::MO_MORE())
                        .variant(Prop::bind(move || match props.variant.get() { MapControlsVariant::Bar => ToolbarVariant::Bar, MapControlsVariant::Keys => ToolbarVariant::Keys }))
                        .on_use(move |i: &u32| cx.emit(MapControlsEvent::Use(*i)))
                )
                .child(
                    led_bar().label(copy::MO_ZOOM()).value(props.zoom).readout(copy::MO_ZOOM_READ()).segments(12u32).variant(LedBarVariant::Block).size(Size::Small)
                )
        })
    })
}
