//! 1779 FuelPolicy: the fuel rule for the rental: the policy, the level at pickup and the refuel fee, the level on a row of lamps, and a note on returning it full. (compose cd2e5442)

use ely_nsh_base::{CalloutVariant, DescriptionListVariant, LedBarVariant, StackVariant, callout, description_list, led_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FuelPolicy`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FuelPolicyProps {
    /// The policy, the level at pickup and the fee, as shown.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// The fuel at pickup, 0 to 1.
    #[prop(default)]
    pub level: Prop<f32>,
    /// Rows or cells.
    #[prop(default)]
    pub variant: Prop<FuelPolicyVariant>,
}

/// The looks of [`FuelPolicy`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FuelPolicyVariant {
    /// Rows.
    #[default]
    Rows,
    /// Cells.
    Cells,
}

/// the fuel rule for the rental: the policy, the level at pickup and the refuel fee, the level on a row of lamps, and a note on returning it full.
#[component]
pub fn FuelPolicy(props: FuelPolicyProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    description_list().title(copy::FP_TITLE()).terms(split(copy::FP_TERMS())).details(props.details)
                        .variant(Prop::bind(move || match props.variant.get() { FuelPolicyVariant::Rows => DescriptionListVariant::Rows, FuelPolicyVariant::Cells => DescriptionListVariant::Cells }))
                )
                .child(
                    led_bar().label(copy::FP_LEVEL()).value(props.level).readout(copy::FP_LEVEL_READ()).segments(8u32).variant(LedBarVariant::Dot)
                )
                .child(
                    callout().title(copy::FP_NOTE()).body(copy::FP_NOTE_BODY()).variant(CalloutVariant::Warning)
                )
        })
    })
}
