//! 2464 SituationReport: a situation report: its title and issue time, the headline figures, its sections as tabs, and a key to export it. (compose 5fb7f096)

use ely_nsh_base::{ButtonVariant, KpiStripVariant, PanelVariant, TabsVariant, button, kpi_strip, panel, tabs};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SituationReport`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SituationReportProps {
    /// The report.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// When it was issued.
    #[prop(default)]
    pub issued: Prop<SharedString>,
    /// The figure names.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// The figures.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// The section names.
    #[prop(default)]
    pub sections: Prop<Vec<SharedString>>,
    /// Each section's text.
    #[prop(default)]
    pub texts: Prop<Vec<SharedString>>,
    /// Underlined or folder tabs.
    #[prop(default)]
    pub variant: Prop<SituationReportVariant>,
}

/// The looks of [`SituationReport`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SituationReportVariant {
    /// Underlined tabs.
    #[default]
    Underline,
    /// Folder tabs.
    Folder,
}

/// What a [`SituationReport`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SituationReportEvent {
    /// Export was pressed.
    Export,
}

/// a situation report: its title and issue time, the headline figures, its sections as tabs, and a key to export it.
#[component]
pub fn SituationReport(props: SituationReportProps, cx: Scope<SituationReportEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            panel().title(props.title).meta(props.issued).variant(PanelVariant::Ruled)
                .child(
                    kpi_strip().label(copy::SR_FIGURES()).items(props.items).values(props.values).variant(KpiStripVariant::Strip)
                )
                .child(
                    tabs().label(copy::SR_SECTIONS()).tabs(props.sections).panels(props.texts).current(0)
                        .variant(Prop::bind(move || match props.variant.get() { SituationReportVariant::Underline => TabsVariant::Underline, SituationReportVariant::Folder => TabsVariant::Folder }))
                )
                .child(
                    button().label(copy::SR_EXPORT()).variant(ButtonVariant::Outline).on_press(move || cx.emit(SituationReportEvent::Export))
                )
        })
    })
}
