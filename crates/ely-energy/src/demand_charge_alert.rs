//! 2384 DemandChargeAlert: a demand charge warning: a notice with keys to shed load or dismiss, and demand now on a dial against the peak that sets the charge. (compose df1b3680)

use ely_nsh_base::{GaugeChartVariant, NotificationVariant, StackVariant, gauge_chart, notification, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DemandChargeAlert`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DemandChargeAlertProps {
    /// When it was raised.
    #[prop(default)]
    pub time: Prop<SharedString>,
    /// Demand now, in kW.
    #[prop(default)]
    pub demand: Prop<f64>,
    /// The peak that sets this month's charge, in kW.
    #[prop(default)]
    pub peak: Prop<f64>,
    /// A card or a row.
    #[prop(default)]
    pub variant: Prop<DemandChargeAlertVariant>,
}

/// The looks of [`DemandChargeAlert`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DemandChargeAlertVariant {
    /// A card.
    #[default]
    Card,
    /// A row.
    Row,
}

/// What a [`DemandChargeAlert`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DemandChargeAlertEvent {
    /// Shed load was pressed.
    Shed,
    /// The notice was dismissed.
    Dismiss,
}

/// a demand charge warning: a notice with keys to shed load or dismiss, and demand now on a dial against the peak that sets the charge.
#[component]
pub fn DemandChargeAlert(props: DemandChargeAlertProps, cx: Scope<DemandChargeAlertEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    notification().title(copy::DC_TITLE()).body(copy::DC_BODY()).time(props.time).actions(split(copy::DC_ACTIONS())).dismiss(copy::DC_DISMISS()).unread(copy::DC_UNREAD()).lit(true)
                        .variant(Prop::bind(move || match props.variant.get() { DemandChargeAlertVariant::Card => NotificationVariant::Card, DemandChargeAlertVariant::Row => NotificationVariant::Row }))
                        .on_action(move |_: &u32| cx.emit(DemandChargeAlertEvent::Shed)).on_dismiss(move || cx.emit(DemandChargeAlertEvent::Dismiss))
                )
                .child(
                    gauge_chart().label(copy::DC_DEMAND()).value(props.demand).max(Prop::bind(move || props.peak.get() * 1.25)).unit(copy::DC_KW()).marks(split(copy::DC_MARKS())).variant(GaugeChartVariant::Meter)
                )
        })
    })
}
