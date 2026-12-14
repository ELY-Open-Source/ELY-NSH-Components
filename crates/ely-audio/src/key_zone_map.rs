//! 1323 KeyZoneMap: key ranges for layered sounds: per layer its name and a two-thumb slider over the keys, with a keyboard below to try them. (compose 39f40aa2)

use ely_nsh_base::{HeadingVariant, KeyboardVariant, NumberRange, Size, SliderVariant, StackVariant, heading, keyboard, slider, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`KeyZoneMap`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct KeyZoneMapProps {
    /// The layer names.
    #[prop(default)]
    pub layers: Prop<Vec<SharedString>>,
    /// Each layer's lowest and highest MIDI note, as flat pairs.
    #[prop(default)]
    pub ranges: Prop<Vec<f64>>,
    /// Paper or ink keys.
    #[prop(default)]
    pub variant: Prop<KeyZoneMapVariant>,
}

/// The looks of [`KeyZoneMap`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum KeyZoneMapVariant {
    /// Paper keys.
    #[default]
    Paper,
    /// Ink keys.
    Ink,
}

/// What a [`KeyZoneMap`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum KeyZoneMapEvent {
    /// A layer's range moved.
    #[args(layer, low, high)]
    Change(u32, u32, u32),
    /// A key was played.
    #[args(pitch)]
    Note(u32),
}

/// key ranges for layered sounds: per layer its name and a two-thumb slider over the keys, with a keyboard below to try them.
#[component]
pub fn KeyZoneMap(props: KeyZoneMapProps, cx: Scope<KeyZoneMapEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let rows = dynamic(move || stack().variant(StackVariant::Column).children(props.layers.get().into_iter().enumerate().map(move |(i, l)| { let i = i as u32; let r = props.ranges.with(|r| vec![r.get(2 * i as usize).copied().unwrap_or(21.0), r.get(2 * i as usize + 1).copied().unwrap_or(108.0)]);
                slider().label(l).format(copy::KZ_NOTE()).value(r).thumbs(split(copy::KZ_THUMBS())).range(NumberRange::new(21.0, 108.0, 1.0)).variant(SliderVariant::Range).size(Size::Small)
                    .on_change(move |v: &Vec<f64>| cx.emit(KeyZoneMapEvent::Change(i, v.first().copied().unwrap_or(21.0) as u32, v.get(1).copied().unwrap_or(108.0) as u32))) })).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::KZ_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    rows
                )
                .child(
                    keyboard().label(copy::KZ_KEYS()).value(2).labels(split(copy::KZ_KEY_WORDS())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { KeyZoneMapVariant::Paper => KeyboardVariant::Paper, KeyZoneMapVariant::Ink => KeyboardVariant::Ink }))
                        .on_note_on(move |n: &u32| cx.emit(KeyZoneMapEvent::Note(*n)))
                )
        })
    })
}
