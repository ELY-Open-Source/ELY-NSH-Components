//! 0773 HosCompliance: a driver's hours of service: driving, duty and weekly hours left as lamp bars, the time to the next required break counting down, a violation called out. (compose ad5a89da)

use ely_nsh_base::{AlertVariant, CountdownVariant, LedBarVariant, PanelVariant, Size, StackVariant, alert, countdown, led_bar, panel, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`HosCompliance`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct HosComplianceProps {
    /// The driver.
    #[prop(default)]
    pub driver: Prop<SharedString>,
    /// Hours left: driving, duty, week.
    #[prop(default)]
    pub left: Prop<Vec<f64>>,
    /// The limits for each.
    #[prop(default)]
    pub limits: Prop<Vec<f64>>,
    /// When the next break is due, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub break_at: Prop<f64>,
    /// The rule broken; empty when none.
    #[prop(default)]
    pub violation: Prop<SharedString>,
    /// Block or dot lamps.
    #[prop(default)]
    pub variant: Prop<HosComplianceVariant>,
}

/// The looks of [`HosCompliance`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum HosComplianceVariant {
    /// Block lamps.
    #[default]
    Block,
    /// Dot lamps.
    Dot,
}

/// a driver's hours of service: driving, duty and weekly hours left as lamp bars, the time to the next required break counting down, a violation called out.
#[component]
pub fn HosCompliance(props: HosComplianceProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let look = move || match props.variant.get() { HosComplianceVariant::Block => LedBarVariant::Block, HosComplianceVariant::Dot => LedBarVariant::Dot };
            let bars = dynamic(move || stack().variant(StackVariant::Column).children(split(copy::HS_CLOCKS()).into_iter().enumerate().map(|(i, name)| {
                let left = props.left.with(|l| l.get(i).copied().unwrap_or_default());
                let most = props.limits.with(|l| l.get(i).copied().unwrap_or(1.0)).max(f64::MIN_POSITIVE);
                led_bar().label(name).value((left / most).clamp(0.0, 1.0) as f32).readout(SharedString::from(copy::HS_HOURS().replace("{h}", &format!("{left:.1}")))).segments(12).variant(look())
            })).into_element());
            let broken = dynamic(move || if props.violation.with(|v| v.is_empty()) { stack().into_element() } else {
                alert().title(copy::HS_VIOLATION()).body(props.violation.get()).variant(AlertVariant::Danger).into_element() });
            panel().title(props.driver).meta(copy::HS_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    bars
                )
                .child(
                    countdown().label(copy::HS_BREAK()).target(props.break_at).units(split(copy::HS_UNITS())).done(copy::HS_BREAK_NOW()).variant(CountdownVariant::Inline).size(Size::Small)
                )
                .child(
                    broken
                )
        })
    })
}
