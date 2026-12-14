//! 1822 LayerPicker: how the map looks: the base map as segments, and the layers over it as boxes with a line on each. (compose f117ead0)

use ely_nsh_base::{CheckboxGroupVariant, SegmentedControlVariant, StackVariant, checkbox_group, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LayerPicker`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LayerPickerProps {
    /// 0 default, 1 satellite, 2 terrain.
    #[prop(default)]
    pub base: Prop<u32>,
    /// The layers on.
    #[prop(default)]
    pub layers: Prop<Vec<SharedString>>,
    /// A list or cards.
    #[prop(default)]
    pub variant: Prop<LayerPickerVariant>,
}

/// The looks of [`LayerPicker`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LayerPickerVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Cards,
}

/// What a [`LayerPicker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LayerPickerEvent {
    /// The base map changed.
    #[args(base)]
    Base(u32),
    /// The layers changed.
    #[args(layers)]
    Layers(Vec<String>),
}

/// how the map looks: the base map as segments, and the layers over it as boxes with a line on each.
#[component]
pub fn LayerPicker(props: LayerPickerProps, cx: Scope<LayerPickerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::LP_BASE()).items(split(copy::LP_BASES())).value(props.base).variant(SegmentedControlVariant::Solid)
                        .on_change(move |i: &u32| cx.emit(LayerPickerEvent::Base(*i)))
                )
                .child(
                    checkbox_group().label(copy::LP_LAYERS()).items(split(copy::LP_OVERLAYS())).hints(split(copy::LP_HINTS())).value(props.layers)
                        .variant(Prop::bind(move || match props.variant.get() { LayerPickerVariant::List => CheckboxGroupVariant::List, LayerPickerVariant::Cards => CheckboxGroupVariant::Card }))
                        .on_change(move |v: &Vec<String>| cx.emit(LayerPickerEvent::Layers(v.clone())))
                )
        })
    })
}
