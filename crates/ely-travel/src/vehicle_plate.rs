//! 1737 VehiclePlate: the number plate to look for, set large on a plate, with the car's make, colour and a lamp that blinks when it is near. (compose f117ead0)

use ely_nsh_base::{BarcodeVariant, FrameVariant, LedIndicatorVariant, SilkscreenLabelVariant, Size, StackVariant, barcode, frame, led_indicator, silkscreen_label, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`VehiclePlate`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VehiclePlateProps {
    /// The number plate.
    #[prop(default)]
    pub plate: Prop<SharedString>,
    /// The make and colour.
    #[prop(default)]
    pub car: Prop<SharedString>,
    /// The car is near.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// An ink or plate barcode look.
    #[prop(default)]
    pub variant: Prop<VehiclePlateVariant>,
}

/// The looks of [`VehiclePlate`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VehiclePlateVariant {
    /// Ink.
    #[default]
    Ink,
    /// A plate.
    Plate,
}

/// the number plate to look for, set large on a plate, with the car's make, colour and a lamp that blinks when it is near.
#[component]
pub fn VehiclePlate(props: VehiclePlateProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            frame().tag(copy::VP_TAG()).variant(FrameVariant::Bracket)
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            barcode().value(props.plate).label(copy::VP_LABEL()).size(Size::Large)
                                .variant(Prop::bind(move || match props.variant.get() { VehiclePlateVariant::Ink => BarcodeVariant::Ink, VehiclePlateVariant::Plate => BarcodeVariant::Plate }))
                        )
                        .child(
                            stack().variant(StackVariant::Row)
                                .child(
                                    silkscreen_label().text(props.car).variant(SilkscreenLabelVariant::Boxed)
                                )
                                .child(
                                    led_indicator().label(copy::VP_NEAR()).lit(props.checked).on(copy::VP_HERE()).off(copy::VP_AWAY()).variant(LedIndicatorVariant::Accent)
                                )
                        )
                )
        })
    })
}
