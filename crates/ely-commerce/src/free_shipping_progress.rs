//! 0631 FreeShippingProgress: how far the cart is from free shipping as a filling bar, with what is left to add, turning to an unlocked note once it is there. (compose bb3b4726)

use ely_nsh_base::{LedIndicatorVariant, ProgressBarVariant, Size, StackVariant, TextVariant, led_indicator, progress_bar, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FreeShippingProgress`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FreeShippingProgressProps {
    /// The cart's subtotal.
    #[prop(default)]
    pub subtotal: Prop<f64>,
    /// The subtotal that ships free.
    #[prop(default)]
    pub threshold: Prop<f64>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// A filled or celled bar.
    #[prop(default)]
    pub variant: Prop<FreeShippingProgressVariant>,
    /// The bar's size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`FreeShippingProgress`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FreeShippingProgressVariant {
    /// A filled bar.
    #[default]
    Fill,
    /// A celled bar.
    Cells,
}

/// how far the cart is from free shipping as a filling bar, with what is left to add, turning to an unlocked note once it is there.
#[component]
pub fn FreeShippingProgress(props: FreeShippingProgressProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let left = move || (props.threshold.get() - props.subtotal.get()).max(0.0);
            stack().variant(StackVariant::Column)
                .child(
                    progress_bar().label(copy::FS_LABEL()).format(copy::FS_FORMAT()).size(props.size)
                        .value(Prop::bind(move || (props.subtotal.get() / props.threshold.get().max(0.01)).min(1.0)))
                        .variant(Prop::bind(move || match props.variant.get() { FreeShippingProgressVariant::Fill => ProgressBarVariant::Fill, FreeShippingProgressVariant::Cells => ProgressBarVariant::Cells }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            led_indicator().label(copy::FS_LAMP()).lit(Prop::bind(move || left() == 0.0)).on(copy::FS_FREE()).off(copy::FS_NOT_YET()).variant(LedIndicatorVariant::Signal).size(Size::Small)
                        )
                        .child(
                            text().variant(TextVariant::Body).text(Prop::bind(move || SharedString::from(if left() == 0.0 { copy::FS_UNLOCKED().to_string() } else {
                                copy::FS_ADD().replace("{amount}", &format!("{:.2}", left())).replace("{currency}", &props.currency.get()) })))
                        )
                )
        })
    })
}
