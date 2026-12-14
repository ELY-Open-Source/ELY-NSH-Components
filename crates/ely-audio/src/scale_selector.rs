//! 1327 ScaleSelector: the scale notes snap to: the root, the list of scales, and the notes of the scale chosen. (compose 39f40aa2)

use ely_nsh_base::{ListBoxVariant, SelectItem, Size, StackVariant, dropdown_menu, list_box, mono_readout, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ScaleSelector`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ScaleSelectorProps {
    /// The root notes.
    #[prop(default)]
    pub roots: Prop<Vec<SharedString>>,
    /// The root in use.
    #[prop(default)]
    pub root: Prop<u32>,
    /// The scale names.
    #[prop(default)]
    pub scales: Prop<Vec<SharedString>>,
    /// Each scale's steps from the root, as semitones joined by spaces.
    #[prop(default)]
    pub steps: Prop<Vec<SharedString>>,
    /// Outline or quiet list.
    #[prop(default)]
    pub variant: Prop<ScaleSelectorVariant>,
}

/// The looks of [`ScaleSelector`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ScaleSelectorVariant {
    /// An outlined list.
    #[default]
    Outline,
    /// A quiet list.
    Quiet,
}

/// What a [`ScaleSelector`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ScaleSelectorEvent {
    /// Another root was chosen.
    #[args(root)]
    Root(u32),
    /// Another scale was chosen.
    #[args(scale)]
    Scale(u32),
}

/// the scale notes snap to: the root, the list of scales, and the notes of the scale chosen.
#[component]
pub fn ScaleSelector(props: ScaleSelectorProps, cx: Scope<ScaleSelectorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let base = signal(props.root.get_untracked());
            effect(move || base.set(props.root.get()));
            let pick = signal(0usize);
            let items = move || props.scales.with(|s| s.iter().enumerate().map(|(i, n)| SelectItem::new(i.to_string(), n.clone())).collect::<Vec<_>>());
            let notes = move || { let k = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"]; let r = base.get() as usize; SharedString::from(props.steps.with(|s| s.get(pick.get()).map(|x| x.split(' ').filter_map(|t| t.parse::<usize>().ok()).map(|t| k[(r + t) % 12]).collect::<Vec<_>>().join(" ")).unwrap_or_default())) };
            stack().variant(StackVariant::Column)
                .child(
                    dropdown_menu().label(copy::SE_ROOT()).trigger(copy::SE_PICK()).checked(copy::SE_CHECKED()).items(props.roots).value(Prop::bind(move || base.get())).size(Size::Small).on_change(move |i: &u32| { base.set(*i); cx.emit(ScaleSelectorEvent::Root(*i)) })
                )
                .child(
                    list_box().label(copy::SE_SCALES()).items(Prop::bind(items)).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { ScaleSelectorVariant::Outline => ListBoxVariant::Outline, ScaleSelectorVariant::Quiet => ListBoxVariant::Quiet }))
                        .on_change(move |v: &String| if let Ok(i) = v.parse::<usize>() { pick.set(i); cx.emit(ScaleSelectorEvent::Scale(i as u32)) })
                )
                .child(
                    mono_readout().label(copy::SE_NOTES()).value(Prop::bind(notes)).places(24).size(Size::Small)
                )
        })
    })
}
