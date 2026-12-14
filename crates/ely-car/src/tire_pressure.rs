//! 1620 TirePressure: the four tyres from above, each with its pressure, and a line that names the low ones. (compose eaaaed5c)

use ely_nsh_base::{MonoReadoutVariant, PanelVariant, Size, StackVariant, TextVariant, mono_readout, panel, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TirePressure`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TirePressureProps {
    /// The pressures: front left, front right, rear left, rear right.
    #[prop(default)]
    pub pressures: Prop<Vec<f64>>,
    /// The pressure below which a tyre is low.
    #[prop(default)]
    pub low: Prop<f64>,
    /// LCD or framed readouts.
    #[prop(default)]
    pub variant: Prop<TirePressureVariant>,
}

/// The looks of [`TirePressure`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TirePressureVariant {
    /// LCD readouts.
    #[default]
    Lcd,
    /// Framed readouts.
    Frame,
}

/// the four tyres from above, each with its pressure, and a line that names the low ones.
#[component]
pub fn TirePressure(props: TirePressureProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let cells = dynamic(move || {
              let look = match props.variant.get() { TirePressureVariant::Lcd => MonoReadoutVariant::Lcd, TirePressureVariant::Frame => MonoReadoutVariant::Frame };
              stack().variant(StackVariant::Grid).columns(2).children(props.pressures.get().into_iter().zip(ely_nsh_base::copy::parts(copy::TP_WHEELS()).into_iter()).map(move |(p, w)| mono_readout().label(w).value(SharedString::from(format!("{p:.1}"))).unit(copy::TP_UNIT()).places(4).variant(look).size(Size::Small).into_element()).collect::<Vec<_>>())
            });
            let note = move || {
              let low = props.pressures.with(|p| p.iter().zip(ely_nsh_base::copy::parts(copy::TP_WHEELS()).into_iter()).filter(|(x, _)| **x < props.low.get()).map(|(_, w)| w).collect::<Vec<_>>());
              SharedString::from(if low.is_empty() { copy::TP_OK().to_string() } else { copy::TP_LOW().replace("{wheels}", &low.join(", ")) })
            };
            panel().title(copy::TP_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            cells
                        )
                        .child(
                            text().text(Prop::bind(note)).variant(TextVariant::Muted)
                        )
                )
        })
    })
}
