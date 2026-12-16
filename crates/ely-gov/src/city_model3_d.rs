//! 2447 CityModel3D: the 3D city model: the camera view to show, the rendered view, a dial for the heading, and the layers drawn. (compose 5fb7f096)

use ely_nsh_base::{ChipSelectVariant, ImageVariant, Size, StackVariant, chip_select, image, knob, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CityModel3D`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CityModel3DProps {
    /// The rendered aerial, street and section views.
    #[prop(default)]
    pub renders: Prop<Vec<SharedString>>,
    /// The model layers.
    #[prop(default)]
    pub layers: Prop<Vec<SharedString>>,
    /// The camera heading, in degrees.
    #[prop(default)]
    pub heading: Prop<f64>,
    /// A framed or plated render.
    #[prop(default)]
    pub variant: Prop<CityModel3DVariant>,
}

/// The looks of [`CityModel3D`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CityModel3DVariant {
    /// A framed render.
    #[default]
    Frame,
    /// A plated render.
    Plate,
}

/// What a [`CityModel3D`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CityModel3DEvent {
    /// The heading was turned.
    #[args(heading)]
    Turn(f64),
    /// The layers drawn changed.
    #[args(layers)]
    Layers(Vec<String>),
}

/// the 3D city model: the camera view to show, the rendered view, a dial for the heading, and the layers drawn.
#[component]
pub fn CityModel3D(props: CityModel3DProps, cx: Scope<CityModel3DEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let view = signal(0u32);
            let drawn = signal(props.layers.get_untracked());
            effect(move || drawn.set(props.layers.get()));
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::C3_VIEW()).items(split(copy::C3_VIEWS())).value(Prop::bind(move || view.get())).size(Size::Small).on_change(move |i: &u32| view.set(*i))
                )
                .child(
                    image().src(Prop::bind(move || props.renders.with(|r| r.get(view.get() as usize).cloned().unwrap_or_default()))).alt(copy::C3_RENDER()).fallback(copy::C3_NO_RENDER()).ratio(1.78)
                        .variant(Prop::bind(move || match props.variant.get() { CityModel3DVariant::Frame => ImageVariant::Frame, CityModel3DVariant::Plate => ImageVariant::Plate }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            knob().label(copy::C3_HEADING()).value(Prop::bind(move || props.heading.get() as f32)).min(0.0).max(359.0).step(1.0).size(Size::Small)
                                .on_change(move |v: &f32| cx.emit(CityModel3DEvent::Turn(*v as f64)))
                        )
                        .child(
                            chip_select().label(copy::C3_LAYERS()).items(props.layers).value(Prop::bind(move || drawn.get())).variant(ChipSelectVariant::Outline).size(Size::Small)
                                .on_change(move |v: &Vec<String>| { drawn.set(v.iter().map(|x| SharedString::from(x.clone())).collect()); cx.emit(CityModel3DEvent::Layers(v.clone())) })
                        )
                )
        })
    })
}
