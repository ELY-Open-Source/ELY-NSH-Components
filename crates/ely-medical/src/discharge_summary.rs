//! 0871 DischargeSummary: going home from hospital: the stay set out as terms, the medicines to take at home, the instructions ticked as understood, and a key to print once all are ticked. (compose 3d84b62d)

use ely_nsh_base::{ButtonVariant, DescriptionListVariant, ListVariant, PanelVariant, button, checkbox_group, description_list, list, panel};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DischargeSummary`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DischargeSummaryProps {
    /// Admitted, discharged, diagnosis, follow-up.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// The medicines to take at home.
    #[prop(default)]
    pub medicines: Prop<Vec<SharedString>>,
    /// Each one's dose and times.
    #[prop(default)]
    pub doses: Prop<Vec<SharedString>>,
    /// The instructions to understand.
    #[prop(default)]
    pub instructions: Prop<Vec<SharedString>>,
    /// Rows or cells.
    #[prop(default)]
    pub variant: Prop<DischargeSummaryVariant>,
}

/// The looks of [`DischargeSummary`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DischargeSummaryVariant {
    /// Rows.
    #[default]
    Rows,
    /// Cells.
    Cells,
}

/// What a [`DischargeSummary`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DischargeSummaryEvent {
    /// Printing was asked for.
    Print,
}

/// going home from hospital: the stay set out as terms, the medicines to take at home, the instructions ticked as understood, and a key to print once all are ticked.
#[component]
pub fn DischargeSummary(props: DischargeSummaryProps, cx: Scope<DischargeSummaryEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let ticked = signal(0usize);
            panel().title(copy::DH_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    description_list().title(copy::DH_STAY()).terms(split(copy::DH_TERMS())).details(props.details)
                        .variant(Prop::bind(move || match props.variant.get() { DischargeSummaryVariant::Rows => DescriptionListVariant::Rows, DischargeSummaryVariant::Cells => DescriptionListVariant::Cells }))
                )
                .child(
                    list().label(copy::DH_MEDICINES()).items(props.medicines).descriptions(props.doses).empty(copy::DH_NO_MEDICINES()).variant(ListVariant::Index)
                )
                .child(
                    checkbox_group().label(copy::DH_UNDERSTOOD()).items(props.instructions).on_change(move |v: &Vec<String>| ticked.set(v.len()))
                )
                .child(
                    button().label(copy::DH_PRINT()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || ticked.get() < props.instructions.with(|i| i.len()))).on_press(move || cx.emit(DischargeSummaryEvent::Print))
                )
        })
    })
}
