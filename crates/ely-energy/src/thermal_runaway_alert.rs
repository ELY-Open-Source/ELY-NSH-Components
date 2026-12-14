//! 2345 ThermalRunawayAlert: a thermal runaway warning: a banner naming the rack, the temperature, its rise and the gas reading, and a held key to isolate the rack. (compose df1b3680)

use ely_nsh_base::{BannerVariant, DescriptionListVariant, HoldButtonVariant, LedIndicatorVariant, StackVariant, banner, description_list, hold_button, led_indicator, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ThermalRunawayAlert`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ThermalRunawayAlertProps {
    /// The rack.
    #[prop(default)]
    pub rack: Prop<SharedString>,
    /// Hottest cell, temperature rise and gas reading.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// Past the runaway threshold.
    #[prop(default)]
    pub breached: Prop<bool>,
    /// An emergency or a confirm key.
    #[prop(default)]
    pub variant: Prop<ThermalRunawayAlertVariant>,
}

/// The looks of [`ThermalRunawayAlert`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ThermalRunawayAlertVariant {
    /// An emergency key.
    #[default]
    Emergency,
    /// A confirm key.
    Confirm,
}

/// What a [`ThermalRunawayAlert`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ThermalRunawayAlertEvent {
    /// Isolate was held.
    Isolate,
}

/// a thermal runaway warning: a banner naming the rack, the temperature, its rise and the gas reading, and a held key to isolate the rack.
#[component]
pub fn ThermalRunawayAlert(props: ThermalRunawayAlertProps, cx: Scope<ThermalRunawayAlertEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    banner().message(Prop::bind(move || SharedString::from(copy::TR_MESSAGE().replace("{rack}", &props.rack.get())))).variant(BannerVariant::Warning)
                )
                .child(
                    led_indicator().label(copy::TR_THRESHOLD()).lit(props.breached).on(copy::TR_PAST()).off(copy::TR_BELOW()).variant(LedIndicatorVariant::Accent)
                )
                .child(
                    description_list().terms(split(copy::TR_TERMS())).details(props.details).variant(DescriptionListVariant::Rows)
                )
                .child(
                    hold_button().label(copy::TR_ISOLATE())
                        .variant(Prop::bind(move || match props.variant.get() { ThermalRunawayAlertVariant::Emergency => HoldButtonVariant::Emergency, ThermalRunawayAlertVariant::Confirm => HoldButtonVariant::Confirm }))
                        .on_confirm(move || cx.emit(ThermalRunawayAlertEvent::Isolate))
                )
        })
    })
}
