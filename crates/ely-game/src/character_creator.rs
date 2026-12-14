//! 2120 CharacterCreator: making a character: their name, a body type, height and build on sliders, an armor dye, and a key to roll a random look. (compose d6285785)

use ely_nsh_base::{AvatarVariant, ButtonVariant, ColorSwatchPickerVariant, NumberRange, Size, StackVariant, avatar, button, color_swatch_picker, form, segmented_control, slider, stack, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CharacterCreator`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CharacterCreatorProps {
    /// The character's name.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The body type.
    #[prop(default)]
    pub body: Prop<u32>,
    /// Height, 0 to 100.
    #[prop(default)]
    pub height: Prop<f64>,
    /// Build, 0 to 100.
    #[prop(default)]
    pub build: Prop<f64>,
    /// The armor dye.
    #[prop(default)]
    pub dye: Prop<u32>,
    /// A strip or grid of dyes.
    #[prop(default)]
    pub variant: Prop<CharacterCreatorVariant>,
}

/// The looks of [`CharacterCreator`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CharacterCreatorVariant {
    /// A strip of dyes.
    #[default]
    Strip,
    /// A grid of dyes.
    Grid,
}

/// What a [`CharacterCreator`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CharacterCreatorEvent {
    /// The name changed.
    #[args(name)]
    Name(String),
    /// A random look was asked for.
    Random,
    /// The character was finished.
    Done,
}

/// making a character: their name, a body type, height and build on sliders, an armor dye, and a key to roll a random look.
#[component]
pub fn CharacterCreator(props: CharacterCreatorProps, cx: Scope<CharacterCreatorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            form().title(copy::CC_TITLE())
                .child(
                    avatar().name(Prop::bind(move || if props.name.with(|n| n.is_empty()) { SharedString::from(copy::CC_UNNAMED()) } else { props.name.get() })).variant(AvatarVariant::Ink).size(Size::Large)
                )
                .child(
                    text_field().label(copy::CC_NAME()).value(props.name).placeholder(copy::CC_NAME_HINT()).on_change(move |v: &String| cx.emit(CharacterCreatorEvent::Name(v.clone())))
                )
                .child(
                    segmented_control().label(copy::CC_BODY()).items(split(copy::CC_BODIES())).value(props.body)
                )
                .child(
                    slider().label(copy::CC_HEIGHT()).range(NumberRange::new(0.0, 100.0, 1.0)).format(copy::CC_VALUE()).value(Prop::bind(move || vec![props.height.get()]))
                )
                .child(
                    slider().label(copy::CC_BUILD()).range(NumberRange::new(0.0, 100.0, 1.0)).format(copy::CC_VALUE()).value(Prop::bind(move || vec![props.build.get()]))
                )
                .child(
                    color_swatch_picker().label(copy::CC_DYE()).names(split(copy::CC_DYES())).value(props.dye)
                        .variant(Prop::bind(move || match props.variant.get() { CharacterCreatorVariant::Strip => ColorSwatchPickerVariant::Strip, CharacterCreatorVariant::Grid => ColorSwatchPickerVariant::Grid }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::CC_RANDOM()).variant(ButtonVariant::Outline).on_press(move || cx.emit(CharacterCreatorEvent::Random))
                        )
                        .child(
                            button().label(copy::CC_DONE()).variant(ButtonVariant::Primary).on_press(move || cx.emit(CharacterCreatorEvent::Done))
                        )
                )
        })
    })
}
