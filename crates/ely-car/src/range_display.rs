//! 1618 RangeDisplay: how far the car goes on what is left, in big digits over a bar of the charge. (compose eaaaed5c)

use ely_nsh_base::{MonoReadoutVariant, ProgressBarVariant, Size, StackVariant, mono_readout, progress_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RangeDisplay`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RangeDisplayProps {
    /// The range left.
    #[prop(default)]
    pub range: Prop<f64>,
    /// The charge or fuel left, 0 to 100.
    #[prop(default)]
    pub charge: Prop<f64>,
    /// A fill or cell bar.
    #[prop(default)]
    pub variant: Prop<RangeDisplayVariant>,
}

/// The looks of [`RangeDisplay`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RangeDisplayVariant {
    /// A fill bar.
    #[default]
    Fill,
    /// A cell bar.
    Cells,
}

/// how far the car goes on what is left, in big digits over a bar of the charge.
#[component]
pub fn RangeDisplay(props: RangeDisplayProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    mono_readout().label(copy::RD_LABEL()).value(Prop::bind(move || SharedString::from(format!("{:.0}", props.range.get())))).unit(copy::RD_UNIT()).places(4).variant(MonoReadoutVariant::Lcd).size(Size::Large)
                )
                .child(
                    progress_bar().label(copy::RD_CHARGE()).value(props.charge).format(copy::RD_PERCENT())
                        .variant(Prop::bind(move || match props.variant.get() { RangeDisplayVariant::Fill => ProgressBarVariant::Fill, RangeDisplayVariant::Cells => ProgressBarVariant::Cells }))
                )
        })
    })
}
