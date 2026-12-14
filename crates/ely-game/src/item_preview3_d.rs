//! 2159 ItemPreview3D: an item seen from the front, side and top as drafted views, turned by a dial, zoomed by a slider, with a key to try it on. (compose d6285785)

use ely_nsh_base::{ButtonVariant, ImageVariant, NumberRange, Size, StackVariant, button, image, knob, segmented_control, slider, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ItemPreview3D`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ItemPreview3DProps {
    /// The front, side and top pictures.
    #[prop(default)]
    pub views: Prop<Vec<SharedString>>,
    /// The item.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// How far it is turned, in degrees.
    #[prop(default)]
    pub turn: Prop<f64>,
    /// The zoom, 50 to 200 percent.
    #[prop(default)]
    pub zoom: Prop<f64>,
    /// A frame or plate.
    #[prop(default)]
    pub variant: Prop<ItemPreview3DVariant>,
}

/// The looks of [`ItemPreview3D`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ItemPreview3DVariant {
    /// A frame.
    #[default]
    Frame,
    /// A plate.
    Plate,
}

/// What a [`ItemPreview3D`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ItemPreview3DEvent {
    /// The view changed.
    #[args(view)]
    View(u32),
    /// The item was turned.
    #[args(degrees)]
    Turn(f32),
    /// Try on was pressed.
    Try,
}

/// an item seen from the front, side and top as drafted views, turned by a dial, zoomed by a slider, with a key to try it on.
#[component]
pub fn ItemPreview3D(props: ItemPreview3DProps, cx: Scope<ItemPreview3DEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    image().src(Prop::bind(move || props.views.with(|v| v.get(at.get() as usize).cloned().unwrap_or_default()))).alt(props.name).fallback(copy::IP_NO_PICTURE()).ratio(1.0)
                        .variant(Prop::bind(move || match props.variant.get() { ItemPreview3DVariant::Frame => ImageVariant::Frame, ItemPreview3DVariant::Plate => ImageVariant::Plate }))
                )
                .child(
                    segmented_control().label(copy::IP_VIEW()).items(split(copy::IP_VIEWS())).value(Prop::bind(move || at.get())).on_change(move |i: &u32| { at.set(*i); cx.emit(ItemPreview3DEvent::View(*i)) })
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            knob().label(copy::IP_TURN()).value(Prop::bind(move || props.turn.get() as f32)).min(0.0).max(360.0).size(Size::Small)
                                .on_change(move |v: &f32| cx.emit(ItemPreview3DEvent::Turn(*v)))
                        )
                        .child(
                            slider().label(copy::IP_ZOOM()).range(NumberRange::new(50.0, 200.0, 1.0)).format(copy::IP_PERCENT()).value(Prop::bind(move || vec![props.zoom.get()]))
                        )
                )
                .child(
                    button().label(copy::IP_TRY()).variant(ButtonVariant::Primary).on_press(move || cx.emit(ItemPreview3DEvent::Try))
                )
        })
    })
}
