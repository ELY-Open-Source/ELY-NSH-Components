//! 2225 ShiftReport: the end-of-shift report: the shift and its date, the shift's output, scrap and downtime, notes for the next shift, and a key to hand over. (compose 0b56c0d9)

use ely_nsh_base::{ButtonVariant, PanelVariant, TextAreaVariant, button, kpi_strip, panel, text_area};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ShiftReport`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ShiftReportProps {
    /// The shift.
    #[prop(default)]
    pub shift: Prop<SharedString>,
    /// The date.
    #[prop(default)]
    pub date: Prop<SharedString>,
    /// Output, scrap and downtime, with units.
    #[prop(default)]
    pub figures: Prop<Vec<SharedString>>,
    /// Notes so far.
    #[prop(default)]
    pub notes: Prop<SharedString>,
    /// Ruled, ink or inset panel.
    #[prop(default)]
    pub variant: Prop<ShiftReportVariant>,
}

/// The looks of [`ShiftReport`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ShiftReportVariant {
    /// A ruled panel.
    #[default]
    Ruled,
    /// An ink panel.
    Ink,
    /// An inset panel.
    Inset,
}

/// What a [`ShiftReport`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ShiftReportEvent {
    /// The shift was handed over.
    #[args(notes)]
    Handover(String),
}

/// the end-of-shift report: the shift and its date, the shift's output, scrap and downtime, notes for the next shift, and a key to hand over.
#[component]
pub fn ShiftReport(props: ShiftReportProps, cx: Scope<ShiftReportEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let text = signal(props.notes.get_untracked().to_string());
            effect(move || text.set(props.notes.get().to_string()));
            panel().title(props.shift).meta(props.date)
                .variant(Prop::bind(move || match props.variant.get() { ShiftReportVariant::Ruled => PanelVariant::Ruled, ShiftReportVariant::Ink => PanelVariant::Ink, ShiftReportVariant::Inset => PanelVariant::Inset }))
                .child(
                    kpi_strip().label(copy::SR_FIGURES()).items(split(copy::SR_TERMS())).values(props.figures)
                )
                .child(
                    text_area().label(copy::SR_NOTES()).placeholder(copy::SR_NOTES_HINT()).value(Prop::bind(move || SharedString::from(text.get()))).variant(TextAreaVariant::Grow).on_change(move |v: &String| text.set(v.clone()))
                )
                .child(
                    button().label(copy::SR_HANDOVER()).variant(ButtonVariant::Primary).on_press(move || cx.emit(ShiftReportEvent::Handover(text.get_untracked())))
                )
        })
    })
}
