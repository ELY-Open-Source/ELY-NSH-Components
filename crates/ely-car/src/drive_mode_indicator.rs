//! 1628 DriveModeIndicator: the drive mode in use, its name scrolling across a dot matrix. (compose 8def29a6)

use ely_base::{DotMatrixDisplayVariant, SilkscreenLabelVariant, StackVariant, dot_matrix_display, silkscreen_label, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DriveModeIndicator`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DriveModeIndicatorProps {
    /// The mode in use.
    #[prop(default)]
    pub mode: Prop<u32>,
    /// Ink or paper dots.
    #[prop(default)]
    pub variant: Prop<DriveModeIndicatorVariant>,
}

/// The looks of [`DriveModeIndicator`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DriveModeIndicatorVariant {
    /// Ink dots.
    #[default]
    Ink,
    /// Paper dots.
    Paper,
}

/// the drive mode in use, its name scrolling across a dot matrix.
#[component]
pub fn DriveModeIndicator(props: DriveModeIndicatorProps) -> impl IntoElement {
    stack().variant(StackVariant::Row)
        .child(
            silkscreen_label().text(copy::DM_LABEL).variant(SilkscreenLabelVariant::Boxed)
        )
        .child(
            dot_matrix_display().label(copy::DM_LABEL).messages(copy::DM_MODES.split(" | ").map(|m| SharedString::from(m.to_uppercase())).collect::<Vec<_>>()).value(props.mode)
                .variant(Prop::bind(move || match props.variant.get() { DriveModeIndicatorVariant::Ink => DotMatrixDisplayVariant::Ink, DriveModeIndicatorVariant::Paper => DotMatrixDisplayVariant::Paper }))
        )
}
