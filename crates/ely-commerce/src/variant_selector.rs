//! 0593 VariantSelector: a product's colour as swatches and its size as chips, sold-out sizes greyed and unpressable, the pick spelled out under them. (compose bb3b4726)

use ely_nsh_base::{ColorSwatchPickerVariant, Size, StackVariant, TextVariant, color_swatch_picker, stack, text, toggle_chip};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`VariantSelector`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VariantSelectorProps {
    /// The colour names.
    #[prop(default)]
    pub colors: Prop<Vec<SharedString>>,
    /// The size names.
    #[prop(default)]
    pub sizes: Prop<Vec<SharedString>>,
    /// The sizes that are sold out.
    #[prop(default)]
    pub soldout: Prop<Vec<SharedString>>,
    /// Swatches in a grid or a strip.
    #[prop(default)]
    pub variant: Prop<VariantSelectorVariant>,
    /// The swatches' and chips' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`VariantSelector`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VariantSelectorVariant {
    /// Swatches in a grid.
    #[default]
    Grid,
    /// Swatches in a strip.
    Strip,
}

/// What a [`VariantSelector`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VariantSelectorEvent {
    /// A colour and size were picked.
    #[args(color, size)]
    Change(u32, u32),
}

/// a product's colour as swatches and its size as chips, sold-out sizes greyed and unpressable, the pick spelled out under them.
#[component]
pub fn VariantSelector(props: VariantSelectorProps, cx: Scope<VariantSelectorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let color = signal(0u32);
            let picked = signal(None::<u32>);
            let chips = dynamic(move || stack().variant(StackVariant::Row).children(props.sizes.get().into_iter().enumerate().map(|(i, name)| {
                let out = props.soldout.with(|s| s.contains(&name));
                toggle_chip().label(name).pressed(picked.get() == Some(i as u32)).disabled(out).size(props.size)
                    .on_change(move |_: &bool| { picked.set(Some(i as u32)); cx.emit(VariantSelectorEvent::Change(color.get(), i as u32)) })
            })).into_element());
            let summary = move || SharedString::from(match picked.get() {
                Some(i) => copy::VS_PICKED().replace("{color}", &props.colors.with(|c| c.get(color.get() as usize).cloned().unwrap_or_default())).replace("{size}", &props.sizes.with(|s| s.get(i as usize).cloned().unwrap_or_default())),
                None => copy::VS_PICK().to_string(),
            });
            stack().variant(StackVariant::Column)
                .child(
                    color_swatch_picker().label(copy::VS_COLOR()).names(props.colors).value(Prop::bind(move || color.get())).size(props.size)
                        .variant(Prop::bind(move || match props.variant.get() { VariantSelectorVariant::Grid => ColorSwatchPickerVariant::Grid, VariantSelectorVariant::Strip => ColorSwatchPickerVariant::Strip }))
                        .on_change(move |i: &u32| { color.set(*i); if let Some(s) = picked.get() { cx.emit(VariantSelectorEvent::Change(*i, s)) } })
                )
                .child(
                    text().text(copy::VS_SIZE()).variant(TextVariant::Muted)
                )
                .child(
                    chips
                )
                .child(
                    text().text(Prop::bind(summary)).variant(TextVariant::Body)
                )
        })
    })
}
