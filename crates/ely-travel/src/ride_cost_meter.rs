//! 1771 RideCostMeter: what the ride costs so far: the amount on a readout, the unlock fee, the minute rate and the daily cap, and a ring of how close the cap is. (compose f117ead0)

use ely_nsh_base::{DescriptionListVariant, MonoReadoutVariant, ProgressRingVariant, StackVariant, description_list, mono_readout, progress_ring, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RideCostMeter`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RideCostMeterProps {
    /// Minutes ridden.
    #[prop(default)]
    pub minutes: Prop<f64>,
    /// The unlock fee.
    #[prop(default)]
    pub unlock: Prop<f64>,
    /// The price a minute.
    #[prop(default)]
    pub per_minute: Prop<f64>,
    /// The most a day costs.
    #[prop(default)]
    pub cap: Prop<f64>,
    /// LCD or framed readout.
    #[prop(default)]
    pub variant: Prop<RideCostMeterVariant>,
}

/// The looks of [`RideCostMeter`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RideCostMeterVariant {
    /// An LCD readout.
    #[default]
    Lcd,
    /// A framed readout.
    Frame,
}

/// what the ride costs so far: the amount on a readout, the unlock fee, the minute rate and the daily cap, and a ring of how close the cap is.
#[component]
pub fn RideCostMeter(props: RideCostMeterProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let cost = move || (props.unlock.get() + props.minutes.get() * props.per_minute.get()).min(props.cap.get().max(props.unlock.get()));
            stack().variant(StackVariant::Row)
                .child(
                    mono_readout().label(copy::CM_COST()).value(Prop::bind(move || SharedString::from(format!("{:.2}", cost())))).unit(copy::CM_CURRENCY()).places(6u32)
                        .variant(Prop::bind(move || match props.variant.get() { RideCostMeterVariant::Lcd => MonoReadoutVariant::Lcd, RideCostMeterVariant::Frame => MonoReadoutVariant::Frame }))
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            description_list().title(copy::CM_RATES()).terms(split(copy::CM_TERMS())).details(Prop::bind(move || vec![format!("{:.2}", props.unlock.get()).into(), format!("{:.2}", props.per_minute.get()).into(), format!("{:.2}", props.cap.get()).into()])).variant(DescriptionListVariant::Rows)
                        )
                        .child(
                            progress_ring().label(copy::CM_CAP()).value(Prop::bind(move || if props.cap.get() > 0.0 { cost() / props.cap.get() * 100.0 } else { 0.0 })).format(copy::CM_CAP_READ()).variant(ProgressRingVariant::Ticks)
                        )
                )
        })
    })
}
