//! 1969 FontSizeControl: the reader's text size: a stepped slider from small to huge with smaller and larger keys and a sample line set at the chosen size. (compose 91068e5b)

use ely_nsh_base::{IconButtonVariant, IconGlyph, NumberRange, Size, SliderVariant, StackVariant, TextVariant, icon_button, slider, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FontSizeControl`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FontSizeControlProps {
    /// The chosen size, 0 to 4.
    #[prop(default)]
    pub step: Prop<u32>,
    /// Steps or a bar.
    #[prop(default)]
    pub variant: Prop<FontSizeControlVariant>,
}

/// The looks of [`FontSizeControl`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FontSizeControlVariant {
    /// Steps.
    #[default]
    Steps,
    /// A bar.
    Bar,
}

/// What a [`FontSizeControl`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FontSizeControlEvent {
    /// The size changed.
    #[args(step)]
    Change(u32),
}

/// the reader's text size: a stepped slider from small to huge with smaller and larger keys and a sample line set at the chosen size.
#[component]
pub fn FontSizeControl(props: FontSizeControlProps, cx: Scope<FontSizeControlEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(props.step.get_untracked().min(4));
            effect(move || at.set(props.step.get().min(4)));
            let set = move |v: i32| { let s = v.clamp(0, 4) as u32; at.set(s); cx.emit(FontSizeControlEvent::Change(s)) };
            let sample = dynamic(move || { let s = at.get(); text().text(copy::FZ_SAMPLE()).variant(if s >= 3 { TextVariant::Card } else if s >= 1 { TextVariant::Body } else { TextVariant::Muted }).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            icon_button().glyph(IconGlyph::Collapse).label(copy::FZ_SMALLER()).variant(IconButtonVariant::Outline).size(Size::Small).on_press(move || set(at.get_untracked() as i32 - 1))
                        )
                        .child(
                            slider().label(copy::FZ_LABEL()).format(copy::FZ_FORMAT()).range(NumberRange::new(0.0, 4.0, 1.0)).value(Prop::bind(move || vec![at.get() as f64]))
                                .variant(Prop::bind(move || match props.variant.get() { FontSizeControlVariant::Steps => SliderVariant::Steps, FontSizeControlVariant::Bar => SliderVariant::Bar }))
                                .on_change(move |v: &Vec<f64>| set(v.first().copied().unwrap_or(0.0).round() as i32))
                        )
                        .child(
                            icon_button().glyph(IconGlyph::Expand).label(copy::FZ_LARGER()).variant(IconButtonVariant::Outline).size(Size::Small).on_press(move || set(at.get_untracked() as i32 + 1))
                        )
                )
                .child(
                    sample
                )
        })
    })
}
