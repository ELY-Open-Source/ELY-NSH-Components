//! 1377 EqualizerPresets: listening presets for the equalizer: the presets to pick from, the chosen preset's curve as bars, and a key to save your own. (compose 39f40aa2)

use ely_nsh_base::{ButtonVariant, RadioGroupVariant, Size, SparklineVariant, StackVariant, button, radio_group, sparkline, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EqualizerPresets`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EqualizerPresetsProps {
    /// The presets.
    #[prop(default)]
    pub presets: Prop<Vec<SharedString>>,
    /// Each preset's gain per band, in dB.
    #[prop(default)]
    pub curves: Prop<Vec<Vec<f64>>>,
    /// The preset in use.
    #[prop(default)]
    pub value: Prop<u32>,
    /// List or card presets.
    #[prop(default)]
    pub variant: Prop<EqualizerPresetsVariant>,
}

/// The looks of [`EqualizerPresets`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EqualizerPresetsVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`EqualizerPresets`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EqualizerPresetsEvent {
    /// A preset was chosen.
    #[args(preset)]
    Choose(u32),
    /// Save was pressed.
    Save,
}

/// listening presets for the equalizer: the presets to pick from, the chosen preset's curve as bars, and a key to save your own.
#[component]
pub fn EqualizerPresets(props: EqualizerPresetsProps, cx: Scope<EqualizerPresetsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(props.value.get_untracked());
            effect(move || at.set(props.value.get()));
            let curve = dynamic(move || { let k = at.get() as usize; sparkline().label(props.presets.with(|p| p.get(k).cloned().unwrap_or_default())).values(props.curves.with(|c| c.get(k).cloned().unwrap_or_default())).unit(copy::EP_DB()).variant(SparklineVariant::Bars).size(Size::Large).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    radio_group().label(copy::EP_LABEL()).items(props.presets).value(Prop::bind(move || at.get())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { EqualizerPresetsVariant::List => RadioGroupVariant::List, EqualizerPresetsVariant::Card => RadioGroupVariant::Card }))
                        .on_change(move |i: &u32| { at.set(*i); cx.emit(EqualizerPresetsEvent::Choose(*i)) })
                )
                .child(
                    curve
                )
                .child(
                    button().label(copy::EP_SAVE()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(EqualizerPresetsEvent::Save))
                )
        })
    })
}
