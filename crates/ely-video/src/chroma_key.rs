//! 1416 ChromaKey: the green screen key: the key color, knobs for tolerance, softness and spill, and the picture against its matte. (compose dd463052)

use ely_nsh_base::{ColorPickerVariant, ImageCompareVariant, KnobVariant, Size, StackVariant, color_picker, image_compare, knob, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ChromaKey`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ChromaKeyProps {
    /// The key color.
    #[prop(default)]
    pub color: Prop<SharedString>,
    /// Tolerance, softness and spill, 0 to 1.
    #[prop(default)]
    pub values: Prop<Vec<f32>>,
    /// The picture.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The matte.
    #[prop(default)]
    pub matte: Prop<SharedString>,
    /// Outline or inverse knobs.
    #[prop(default)]
    pub variant: Prop<ChromaKeyVariant>,
}

/// The looks of [`ChromaKey`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ChromaKeyVariant {
    /// Outline knobs.
    #[default]
    Outline,
    /// Inverse knobs.
    Inverse,
}

/// What a [`ChromaKey`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ChromaKeyEvent {
    /// The key color changed.
    #[args(color)]
    Color(String),
    /// A knob moved: 0 tolerance, 1 softness, 2 spill.
    #[args(knob, value)]
    Change(u32, f32),
}

/// the green screen key: the key color, knobs for tolerance, softness and spill, and the picture against its matte.
#[component]
pub fn ChromaKey(props: ChromaKeyProps, cx: Scope<ChromaKeyEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let knobs = dynamic(move || stack().variant(StackVariant::Row).children(ely_nsh_base::copy::parts(copy::CK_KNOBS()).into_iter().enumerate().map(move |(i, n)| { let at = i as u32;
              knob().label(n.clone()).value(props.values.with(|v| v.get(i).copied().unwrap_or(0.5))).min(0.0).max(1.0).step(0.01).size(Size::Small)
                .variant(Prop::bind(move || match props.variant.get() { ChromaKeyVariant::Outline => KnobVariant::Outline, ChromaKeyVariant::Inverse => KnobVariant::Inverse }))
                .on_change(move |v: &f32| cx.emit(ChromaKeyEvent::Change(at, *v))).into_element() }).collect::<Vec<_>>()));
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            color_picker().label(copy::CK_COLOR()).value(props.color).labels(split(copy::CK_PICKER_WORDS())).variant(ColorPickerVariant::Compact).on_change(move |c: &String| cx.emit(ChromaKeyEvent::Color(c.clone())))
                        )
                        .child(
                            knobs
                        )
                )
                .child(
                    image_compare().before(props.src).after(props.matte).labels(split(copy::CK_SIDES())).value(0.5).ratio(1.78).variant(ImageCompareVariant::Wipe)
                )
        })
    })
}
