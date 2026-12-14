//! 2385 EnergyAudit: a home energy audit: how the home scores in each area against similar homes, the fixes with their savings, and a key to book a visit. (compose df1b3680)

use ely_nsh_base::{ButtonVariant, ListVariant, RadarChartVariant, StackVariant, button, list, radar_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EnergyAudit`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EnergyAuditProps {
    /// This home's and similar homes' scores in each area.
    #[prop(default)]
    pub scores: Prop<Vec<Vec<f64>>>,
    /// The fixes recommended.
    #[prop(default)]
    pub fixes: Prop<Vec<SharedString>>,
    /// What each fix saves a year.
    #[prop(default)]
    pub savings: Prop<Vec<SharedString>>,
    /// Filled or outline.
    #[prop(default)]
    pub variant: Prop<EnergyAuditVariant>,
}

/// The looks of [`EnergyAudit`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EnergyAuditVariant {
    /// Filled.
    #[default]
    Filled,
    /// Outline.
    Outline,
}

/// What a [`EnergyAudit`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EnergyAuditEvent {
    /// Book a visit was pressed.
    Book,
}

/// a home energy audit: how the home scores in each area against similar homes, the fixes with their savings, and a key to book a visit.
#[component]
pub fn EnergyAudit(props: EnergyAuditProps, cx: Scope<EnergyAuditEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    radar_chart().label(copy::EA_TITLE()).axes(split(copy::EA_AREAS())).series(split(copy::EA_SERIES())).values(props.scores)
                        .variant(Prop::bind(move || match props.variant.get() { EnergyAuditVariant::Filled => RadarChartVariant::Filled, EnergyAuditVariant::Outline => RadarChartVariant::Outline }))
                )
                .child(
                    list().label(copy::EA_FIXES()).items(props.fixes).descriptions(props.savings).empty(copy::EA_NONE()).variant(ListVariant::Index)
                )
                .child(
                    button().label(copy::EA_BOOK()).variant(ButtonVariant::Primary).on_press(move || cx.emit(EnergyAuditEvent::Book))
                )
        })
    })
}
