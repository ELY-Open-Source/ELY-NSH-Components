//! 1782 DamageReport: reporting damage: the parts hit as chips, how bad it is, photos attached, a line on what happened, and a key to send. (compose f117ead0)

use ely_nsh_base::{AttachmentBarVariant, ChipSelectVariant, FormVariant, SegmentedControlVariant, TextAreaVariant, attachment_bar, chip_select, form, segmented_control, text_area};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DamageReport`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DamageReportProps {
    /// The parts chosen.
    #[prop(default)]
    pub parts: Prop<Vec<SharedString>>,
    /// The photos attached.
    #[prop(default)]
    pub files: Prop<Vec<SharedString>>,
    /// Each photo's size in bytes.
    #[prop(default)]
    pub sizes: Prop<Vec<f64>>,
    /// The report is sending.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// Outline or accent chips.
    #[prop(default)]
    pub variant: Prop<DamageReportVariant>,
}

/// The looks of [`DamageReport`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DamageReportVariant {
    /// Outline chips.
    #[default]
    Outline,
    /// Accent chips.
    Accent,
}

/// What a [`DamageReport`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DamageReportEvent {
    /// Attach was pressed.
    Attach,
    /// Send was pressed with the parts.
    #[args(parts)]
    Send(Vec<String>),
}

/// reporting damage: the parts hit as chips, how bad it is, photos attached, a line on what happened, and a key to send.
#[component]
pub fn DamageReport(props: DamageReportProps, cx: Scope<DamageReportEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let hit = signal(props.parts.get_untracked().iter().map(|s| s.to_string()).collect::<Vec<String>>());
            effect(move || hit.set(props.parts.get().iter().map(|s| s.to_string()).collect::<Vec<String>>()));
            form().title(copy::DR_TITLE()).submit(copy::DR_SEND()).loading(props.loading).variant(FormVariant::Sheet)
                .on_submit(move || cx.emit(DamageReportEvent::Send(hit.get_untracked())))
                .child(
                    chip_select().label(copy::DR_PARTS()).items(split(copy::DR_PART_LIST())).value(props.parts)
                        .variant(Prop::bind(move || match props.variant.get() { DamageReportVariant::Outline => ChipSelectVariant::Outline, DamageReportVariant::Accent => ChipSelectVariant::Accent }))
                        .on_change(move |v: &Vec<String>| hit.set(v.clone()))
                )
                .child(
                    segmented_control().label(copy::DR_SEVERITY()).items(split(copy::DR_LEVELS())).value(0u32).variant(SegmentedControlVariant::Solid)
                )
                .child(
                    attachment_bar().label(copy::DR_PHOTOS()).files(props.files).sizes(props.sizes).max(4u32).labels(ely_nsh_base::copy::parts_n(copy::DR_ATTACH(), 5).into_iter().map(SharedString::from).collect::<Vec<_>>()).variant(AttachmentBarVariant::Rail)
                        .on_add(move || cx.emit(DamageReportEvent::Attach))
                )
                .child(
                    text_area().label(copy::DR_WHAT()).placeholder(copy::DR_WHAT_HINT()).max(400u32).variant(TextAreaVariant::Fixed)
                )
        })
    })
}
