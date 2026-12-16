//! 1774 NoRideZones: where riding stops or slows: each area with its rule on a badge, and the speed allowed in slow areas on a needle gauge. (compose cd2e5442)

use ely_nsh_base::{AnalogGaugeVariant, BadgeVariant, StackVariant, TextVariant, analog_gauge, badge, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`NoRideZones`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct NoRideZonesProps {
    /// The areas.
    #[prop(default)]
    pub areas: Prop<Vec<SharedString>>,
    /// Each area's rule: 0 no riding, 1 slow, 2 no parking.
    #[prop(default)]
    pub rules: Prop<Vec<u32>>,
    /// The speed allowed in slow areas, km/h.
    #[prop(default)]
    pub limit: Prop<f32>,
    /// Panel or ink gauge.
    #[prop(default)]
    pub variant: Prop<NoRideZonesVariant>,
}

/// The looks of [`NoRideZones`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum NoRideZonesVariant {
    /// A panel gauge.
    #[default]
    Panel,
    /// An ink gauge.
    Ink,
}

/// where riding stops or slows: each area with its rule on a badge, and the speed allowed in slow areas on a needle gauge.
#[component]
pub fn NoRideZones(props: NoRideZonesProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let rows = dynamic(move || {
              let rules = props.rules.get();
              stack().variant(StackVariant::Column).children(props.areas.get().into_iter().enumerate().map(|(i, a)| {
                let r = rules.get(i).copied().unwrap_or(0).min(2);
                let look = [BadgeVariant::Accent, BadgeVariant::Outline, BadgeVariant::Ink][r as usize];
                stack().variant(StackVariant::Row).child(badge().label(ely_nsh_base::copy::parts(copy::NZ_RULES()).into_iter().nth(r as usize).unwrap_or_default()).variant(look)).child(text().text(a).variant(TextVariant::Body)).into_element()
              }).collect::<Vec<_>>())
            });
            stack().variant(StackVariant::Row)
                .child(
                    analog_gauge().label(copy::NZ_LIMIT()).value(props.limit).min(0.0).max(25.0).labels(split(copy::NZ_DIAL()))
                        .variant(Prop::bind(move || match props.variant.get() { NoRideZonesVariant::Panel => AnalogGaugeVariant::Panel, NoRideZonesVariant::Ink => AnalogGaugeVariant::Ink }))
                )
                .child(
                    rows
                )
        })
    })
}
