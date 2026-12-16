//! 1111 UsageMeter: one metered charge: the amount used on a segment readout, a lamp bar of how much of the included amount is gone, the overage rate, and the bill this period projects to. (compose ffc44666)

use ely_nsh_base::{DescriptionListVariant, LedBarVariant, PanelVariant, SegmentDisplayVariant, description_list, led_bar, panel, segment_display};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`UsageMeter`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct UsageMeterProps {
    /// What is metered.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// How much is used this period.
    #[prop(default)]
    pub used: Prop<f64>,
    /// How much the plan includes.
    #[prop(default)]
    pub included: Prop<f64>,
    /// The unit counted.
    #[prop(default)]
    pub unit: Prop<SharedString>,
    /// The price of each unit past the included amount.
    #[prop(default)]
    pub rate: Prop<f64>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// LED or LCD readout.
    #[prop(default)]
    pub variant: Prop<UsageMeterVariant>,
}

/// The looks of [`UsageMeter`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum UsageMeterVariant {
    /// LED digits.
    #[default]
    Led,
    /// LCD digits.
    Lcd,
}

/// one metered charge: the amount used on a segment readout, a lamp bar of how much of the included amount is gone, the overage rate, and the bill this period projects to.
#[component]
pub fn UsageMeter(props: UsageMeterProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            panel().title(props.label).meta(Prop::bind(move || SharedString::from(copy::UM_INCLUDED().replace("{n}", &format!("{:.0}", props.included.get())).replace("{unit}", &props.unit.get())))).variant(PanelVariant::Ruled)
                .child(
                    segment_display().label(copy::UM_USED()).value(Prop::bind(move || SharedString::from(format!("{:.0}", props.used.get())))).unit(props.unit).places(7)
                        .variant(Prop::bind(move || match props.variant.get() { UsageMeterVariant::Led => SegmentDisplayVariant::Led, UsageMeterVariant::Lcd => SegmentDisplayVariant::Lcd }))
                )
                .child(
                    led_bar().label(copy::UM_SHARE()).readout(copy::UM_READOUT()).segments(20).variant(LedBarVariant::Block)
                        .value(Prop::bind(move || if props.included.get() > 0.0 { (props.used.get() / props.included.get()).min(1.0) as f32 } else { 1.0 }))
                )
                .child(
                    description_list().title(copy::UM_COST()).terms(Prop::bind(move || ely_nsh_base::copy::parts(copy::UM_TERMS()).into_iter().map(SharedString::from).collect::<Vec<_>>())).variant(DescriptionListVariant::Rows)
                        .details(Prop::bind(move || { let over = (props.used.get() - props.included.get()).max(0.0); vec![SharedString::from(format!("{over:.0} {}", props.unit.get())), SharedString::from(format!("{:.4} {}", props.rate.get(), props.currency.get())), SharedString::from(format!("{:.2} {}", over * props.rate.get(), props.currency.get()))] }))
                )
        })
    })
}
