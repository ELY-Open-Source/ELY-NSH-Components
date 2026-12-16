//! 0821 VisitSummary: what happened at a visit: the clinician and date, the reason, diagnosis and plan set out as terms, the clinician's note folded to a few lines, and a key to download it. (compose 7c58d73b)

use ely_nsh_base::{ButtonVariant, DescriptionListVariant, PanelVariant, button, description_list, panel, truncate};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`VisitSummary`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VisitSummaryProps {
    /// Who was seen.
    #[prop(default)]
    pub clinician: Prop<SharedString>,
    /// When.
    #[prop(default)]
    pub date: Prop<SharedString>,
    /// Reason, diagnosis, plan, follow-up.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// The clinician's note.
    #[prop(default)]
    pub note: Prop<SharedString>,
    /// Rows or cells.
    #[prop(default)]
    pub variant: Prop<VisitSummaryVariant>,
}

/// The looks of [`VisitSummary`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VisitSummaryVariant {
    /// Rows.
    #[default]
    Rows,
    /// Cells.
    Cells,
}

/// What a [`VisitSummary`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VisitSummaryEvent {
    /// The summary was asked for as a file.
    Download,
}

/// what happened at a visit: the clinician and date, the reason, diagnosis and plan set out as terms, the clinician's note folded to a few lines, and a key to download it.
#[component]
pub fn VisitSummary(props: VisitSummaryProps, cx: Scope<VisitSummaryEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(props.clinician).meta(props.date).variant(PanelVariant::Ruled)
                .child(
                    description_list().title(copy::VS_TITLE()).terms(split(copy::VS_TERMS())).details(props.details)
                        .variant(Prop::bind(move || match props.variant.get() { VisitSummaryVariant::Rows => DescriptionListVariant::Rows, VisitSummaryVariant::Cells => DescriptionListVariant::Cells }))
                )
                .child(
                    truncate().text(props.note).lines(3).more(copy::VS_MORE()).less(copy::VS_LESS())
                )
                .child(
                    button().label(copy::VS_DOWNLOAD()).variant(ButtonVariant::Outline).on_press(move || cx.emit(VisitSummaryEvent::Download))
                )
        })
    })
}
