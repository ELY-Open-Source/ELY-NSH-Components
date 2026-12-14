//! 1417 TextTitleEditor: a title's text and type: the words, the font and size, and the alignment. (compose dd463052)

use ely_nsh_base::{NumberFieldVariant, NumberRange, SegmentedControlVariant, Size, StackVariant, TextAreaVariant, dropdown_menu, number_field, segmented_control, stack, text_area};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TextTitleEditor`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TextTitleEditorProps {
    /// The title words.
    #[prop(default)]
    pub text: Prop<SharedString>,
    /// The fonts to choose.
    #[prop(default)]
    pub fonts: Prop<Vec<SharedString>>,
    /// The type size in points.
    #[prop(default)]
    pub points: Prop<f64>,
    /// Outline or solid alignment keys.
    #[prop(default)]
    pub variant: Prop<TextTitleEditorVariant>,
}

/// The looks of [`TextTitleEditor`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TextTitleEditorVariant {
    /// Outline alignment keys.
    #[default]
    Outline,
    /// Solid alignment keys.
    Solid,
}

/// What a [`TextTitleEditor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TextTitleEditorEvent {
    /// The words changed.
    #[args(text)]
    Text(String),
    /// Another font was chosen.
    #[args(font)]
    Font(u32),
    /// The size changed.
    #[args(points)]
    Size(f64),
    /// The alignment changed: 0 left, 1 center, 2 right.
    #[args(align)]
    Align(u32),
}

/// a title's text and type: the words, the font and size, and the alignment.
#[component]
pub fn TextTitleEditor(props: TextTitleEditorProps, cx: Scope<TextTitleEditorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    text_area().label(copy::TT_TEXT()).value(props.text).placeholder(copy::TT_PLACEHOLDER()).max(120).variant(TextAreaVariant::Grow).on_change(move |t: &String| cx.emit(TextTitleEditorEvent::Text(t.clone())))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            dropdown_menu().label(copy::TT_FONT()).trigger(copy::TT_PICK()).checked(copy::TT_CHECKED()).items(props.fonts).size(Size::Small).on_change(move |i: &u32| cx.emit(TextTitleEditorEvent::Font(*i)))
                        )
                        .child(
                            number_field().label(copy::TT_SIZE()).value(props.points).range(NumberRange::new(6.0, 400.0, 1.0)).units(split(copy::TT_UNITS())).variant(NumberFieldVariant::Stepper).size(Size::Small).on_change(move |v: &f64| cx.emit(TextTitleEditorEvent::Size(*v)))
                        )
                )
                .child(
                    segmented_control().label(copy::TT_ALIGN()).items(split(copy::TT_ALIGNS())).value(1).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { TextTitleEditorVariant::Outline => SegmentedControlVariant::Outline, TextTitleEditorVariant::Solid => SegmentedControlVariant::Solid }))
                        .on_change(move |i: &u32| cx.emit(TextTitleEditorEvent::Align(*i)))
                )
        })
    })
}
