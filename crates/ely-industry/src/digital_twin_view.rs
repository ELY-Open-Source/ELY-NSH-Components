//! 2195 DigitalTwinView: an asset's digital twin: its model picture, the layers to show over it, and its live tags with their values. (compose 0b56c0d9)

use ely_nsh_base::{DescriptionListVariant, ImageVariant, Size, StackVariant, chip_select, description_list, image, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DigitalTwinView`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DigitalTwinViewProps {
    /// The asset.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The model picture.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// Each live tag.
    #[prop(default)]
    pub tags: Prop<Vec<SharedString>>,
    /// Each tag's value.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// A frame or a plate.
    #[prop(default)]
    pub variant: Prop<DigitalTwinViewVariant>,
}

/// The looks of [`DigitalTwinView`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DigitalTwinViewVariant {
    /// A frame.
    #[default]
    Frame,
    /// A plate.
    Plate,
}

/// What a [`DigitalTwinView`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DigitalTwinViewEvent {
    /// The shown layers changed.
    #[args(layers)]
    Layers(Vec<String>),
}

/// an asset's digital twin: its model picture, the layers to show over it, and its live tags with their values.
#[component]
pub fn DigitalTwinView(props: DigitalTwinViewProps, cx: Scope<DigitalTwinViewEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    image().src(props.src).alt(props.name).fallback(copy::DT_NO_MODEL()).ratio(1.6)
                        .variant(Prop::bind(move || match props.variant.get() { DigitalTwinViewVariant::Frame => ImageVariant::Frame, DigitalTwinViewVariant::Plate => ImageVariant::Plate }))
                )
                .child(
                    chip_select().label(copy::DT_LAYERS()).items(split(copy::DT_LAYER_NAMES())).size(Size::Small).on_change(move |v: &Vec<String>| cx.emit(DigitalTwinViewEvent::Layers(v.clone())))
                )
                .child(
                    description_list().title(props.name).terms(props.tags).details(props.values).variant(DescriptionListVariant::Cells)
                )
        })
    })
}
