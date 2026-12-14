//! 1408 HslQualifier: the qualifier that picks a color range: hue, saturation and lightness ranges, and chips to show the matte or turn it over. (compose dd463052)

use ely_nsh_base::{NumberRange, Size, SliderVariant, StackVariant, ToggleChipVariant, slider, stack, toggle_chip};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`HslQualifier`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct HslQualifierProps {
    /// The hue, saturation and lightness ranges as low, high pairs, 0 to 100.
    #[prop(default)]
    pub ranges: Prop<Vec<f64>>,
    /// Range or bar rails.
    #[prop(default)]
    pub variant: Prop<HslQualifierVariant>,
}

/// The looks of [`HslQualifier`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum HslQualifierVariant {
    /// Range rails.
    #[default]
    Range,
    /// Bar rails.
    Bar,
}

/// What a [`HslQualifier`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum HslQualifierEvent {
    /// A range moved: 0 hue, 1 saturation, 2 lightness.
    #[args(channel, low, high)]
    Range(u32, f64, f64),
    /// The matte view was switched.
    #[args(on)]
    Matte(bool),
    /// The selection was turned over.
    #[args(on)]
    Invert(bool),
}

/// the qualifier that picks a color range: hue, saturation and lightness ranges, and chips to show the matte or turn it over.
#[component]
pub fn HslQualifier(props: HslQualifierProps, cx: Scope<HslQualifierEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let rails = dynamic(move || stack().variant(StackVariant::Column).children(ely_nsh_base::copy::parts(copy::HQ_CHANNELS()).into_iter().enumerate().map(move |(i, n)| { let at = i as u32;
              slider().label(n.clone()).format(copy::HQ_VALUE()).thumbs(split(copy::HQ_THUMBS())).value(props.ranges.with(|r| vec![r.get(i * 2).copied().unwrap_or(0.0), r.get(i * 2 + 1).copied().unwrap_or(100.0)])).range(NumberRange::new(0.0, 100.0, 1.0)).size(Size::Small)
                .variant(Prop::bind(move || match props.variant.get() { HslQualifierVariant::Range => SliderVariant::Range, HslQualifierVariant::Bar => SliderVariant::Bar }))
                .on_change(move |v: &Vec<f64>| cx.emit(HslQualifierEvent::Range(at, v.first().copied().unwrap_or(0.0), v.get(1).copied().unwrap_or(100.0)))).into_element() }).collect::<Vec<_>>()));
            stack().variant(StackVariant::Column)
                .child(
                    rails
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            toggle_chip().label(copy::HQ_MATTE()).variant(ToggleChipVariant::Ink).size(Size::Small).on_change(move |v: &bool| cx.emit(HslQualifierEvent::Matte(*v)))
                        )
                        .child(
                            toggle_chip().label(copy::HQ_INVERT()).variant(ToggleChipVariant::Accent).size(Size::Small).on_change(move |v: &bool| cx.emit(HslQualifierEvent::Invert(*v)))
                        )
                )
        })
    })
}
