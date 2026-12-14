//! 0718 PackageDimensionsInput: a parcel's length, width, height and weight in fields that share a unit, with the dimensional weight worked out beside them. (compose ad5a89da)

use ely_nsh_base::{NumberFieldVariant, NumberRange, PanelVariant, Size, StackVariant, number_display, number_field, panel, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PackageDimensionsInput`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PackageDimensionsInputProps {
    /// Length, width, height and weight.
    #[prop(default)]
    pub value: Prop<Vec<f64>>,
    /// Spin or stepper fields.
    #[prop(default)]
    pub variant: Prop<PackageDimensionsInputVariant>,
    /// The fields' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`PackageDimensionsInput`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PackageDimensionsInputVariant {
    /// Spin fields.
    #[default]
    Spin,
    /// Stepper fields.
    Stepper,
}

/// What a [`PackageDimensionsInput`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PackageDimensionsInputEvent {
    /// A measure changed: length, width, height, weight.
    #[args(value)]
    Change(Vec<f64>),
}

/// a parcel's length, width, height and weight in fields that share a unit, with the dimensional weight worked out beside them.
#[component]
pub fn PackageDimensionsInput(props: PackageDimensionsInputProps, cx: Scope<PackageDimensionsInputEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let dims = signal(vec![0.0f64; 4]);
            effect(move || dims.set(props.value.get()));
            let unit = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = move |i: usize| dims.with(|d| d.get(i).copied().unwrap_or_default());
            let set = move |i: usize, x: f64| { dims.update(|d| { d.resize(4, 0.0); d[i] = x; }); cx.emit(PackageDimensionsInputEvent::Change(dims.get())) };
            let look = move || match props.variant.get() { PackageDimensionsInputVariant::Spin => NumberFieldVariant::Spin, PackageDimensionsInputVariant::Stepper => NumberFieldVariant::Stepper };
            let fields = dynamic(move || stack().variant(StackVariant::Fold).children(split(copy::PX_SIDES()).into_iter().enumerate().map(|(i, side)|
                number_field().label(side).value(at(i)).range(NumberRange::new(0.0, 300.0, 1.0)).variant(look()).size(props.size).on_change(move |x: &f64| set(i, *x))
            )).into_element());
            panel().title(copy::PX_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    segmented_control().label(copy::PX_UNIT()).items(split(copy::PX_UNITS())).value(Prop::bind(move || unit.get())).size(Size::Small).on_change(move |i: &u32| unit.set(*i))
                )
                .child(
                    fields
                )
                .child(
                    number_field().label(copy::PX_WEIGHT()).value(Prop::bind(move || at(3))).range(NumberRange::new(0.0, 1000.0, 0.1)).size(props.size).variant(Prop::bind(look)).on_change(move |x: &f64| set(3, *x))
                )
                .child(
                    number_display().label(copy::PX_DIM()).decimals(1).value(Prop::bind(move || at(0) * at(1) * at(2) / if unit.get() == 0 { 5000.0 } else { 139.0 }))
                        .unit(Prop::bind(move || split(copy::PX_WEIGHT_UNITS()).get(unit.get() as usize).cloned().unwrap_or_default()))
                )
        })
    })
}
