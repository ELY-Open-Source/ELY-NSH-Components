//! 0653 ExchangeSelector: swapping an item for another colour or size: the new pick on swatches and segments, what it costs or saves against the old one, confirmed with a key. (compose bb3b4726)

use ely_nsh_base::{ButtonVariant, ColorSwatchPickerVariant, NumberDisplayVariant, PanelVariant, SegmentedControlVariant, button, color_swatch_picker, number_display, panel, segmented_control};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ExchangeSelector`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ExchangeSelectorProps {
    /// The item being swapped.
    #[prop(default)]
    pub product: Prop<SharedString>,
    /// The colours to swap to.
    #[prop(default)]
    pub colors: Prop<Vec<SharedString>>,
    /// The sizes to swap to.
    #[prop(default)]
    pub sizes: Prop<Vec<SharedString>>,
    /// What each size costs against the old one.
    #[prop(default)]
    pub differences: Prop<Vec<f64>>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Outlined or solid segments.
    #[prop(default)]
    pub variant: Prop<ExchangeSelectorVariant>,
}

/// The looks of [`ExchangeSelector`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ExchangeSelectorVariant {
    /// Outlined segments.
    #[default]
    Outline,
    /// Solid segments.
    Solid,
}

/// What a [`ExchangeSelector`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ExchangeSelectorEvent {
    /// The swap was confirmed.
    #[args(color, size)]
    Confirm(u32, u32),
}

/// swapping an item for another colour or size: the new pick on swatches and segments, what it costs or saves against the old one, confirmed with a key.
#[component]
pub fn ExchangeSelector(props: ExchangeSelectorProps, cx: Scope<ExchangeSelectorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let color = signal(0u32);
            let size = signal(0u32);
            let diff = move || props.differences.with(|d| d.get(size.get() as usize).copied().unwrap_or_default());
            panel().variant(PanelVariant::Ruled).title(Prop::bind(move || SharedString::from(copy::XC_SWAP().replace("{product}", &props.product.get()))))
                .child(
                    color_swatch_picker().label(copy::XC_COLOR()).names(props.colors).value(Prop::bind(move || color.get())).variant(ColorSwatchPickerVariant::Strip).on_change(move |i: &u32| color.set(*i))
                )
                .child(
                    segmented_control().label(copy::XC_SIZE()).items(props.sizes).value(Prop::bind(move || size.get())).on_change(move |i: &u32| size.set(*i))
                        .variant(Prop::bind(move || match props.variant.get() { ExchangeSelectorVariant::Outline => SegmentedControlVariant::Outline, ExchangeSelectorVariant::Solid => SegmentedControlVariant::Solid }))
                )
                .child(
                    number_display().label(copy::XC_DIFFERENCE()).value(Prop::bind(diff)).decimals(2).unit(props.currency).variant(NumberDisplayVariant::Delta)
                )
                .child(
                    button().label(copy::XC_CONFIRM()).variant(ButtonVariant::Primary).on_press(move || cx.emit(ExchangeSelectorEvent::Confirm(color.get(), size.get())))
                )
        })
    })
}
