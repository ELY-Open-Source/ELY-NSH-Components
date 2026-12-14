//! 0721 BulkShipmentUpload: many shipments from one sheet: dropped, uploading, its problems listed with a jump to each row, its first rows previewed, then created in one go. (compose ad5a89da)

use ely_nsh_base::{ButtonVariant, DataTableVariant, DropzoneVariant, Size, StackVariant, UploadProgressVariant, ValidationSummaryVariant, button, data_table, dropzone, stack, upload_progress, validation_summary};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BulkShipmentUpload`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BulkShipmentUploadProps {
    /// The sheets uploading.
    #[prop(default)]
    pub files: Prop<Vec<SharedString>>,
    /// Each sheet's progress, 0 to 1.
    #[prop(default)]
    pub progress: Prop<Vec<f64>>,
    /// Each sheet's state: 0 queued, 1 uploading, 2 done, 3 failed.
    #[prop(default)]
    pub states: Prop<Vec<u32>>,
    /// The first rows read: reference, recipient, city, weight.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// The problems found.
    #[prop(default)]
    pub errors: Prop<Vec<SharedString>>,
    /// A plate or strip drop zone.
    #[prop(default)]
    pub variant: Prop<BulkShipmentUploadVariant>,
}

/// The looks of [`BulkShipmentUpload`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BulkShipmentUploadVariant {
    /// A drop plate.
    #[default]
    Plate,
    /// A drop strip.
    Strip,
}

/// What a [`BulkShipmentUpload`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BulkShipmentUploadEvent {
    /// Sheets were dropped.
    #[args(files)]
    Drop(Vec<String>),
    /// A problem was opened.
    #[args(problem)]
    Jump(u32),
    /// Creating the shipments was asked for.
    Create,
}

/// many shipments from one sheet: dropped, uploading, its problems listed with a jump to each row, its first rows previewed, then created in one go.
#[component]
pub fn BulkShipmentUpload(props: BulkShipmentUploadProps, cx: Scope<BulkShipmentUploadEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let problems = dynamic(move || if props.errors.with(|e| e.is_empty()) { stack().into_element() } else {
                validation_summary().heading(copy::BU_PROBLEMS()).items(props.errors.get()).label(copy::BU_PROBLEMS_LABEL()).jump(copy::BU_JUMP()).variant(ValidationSummaryVariant::Box)
                    .on_jump(move |i: &u32| cx.emit(BulkShipmentUploadEvent::Jump(*i))).into_element()
            });
            stack().variant(StackVariant::Column)
                .child(
                    dropzone().label(copy::BU_DROP()).labels(split(copy::BU_DROP_WORDS())).accept(split(copy::BU_ACCEPT()))
                        .variant(Prop::bind(move || match props.variant.get() { BulkShipmentUploadVariant::Plate => DropzoneVariant::Plate, BulkShipmentUploadVariant::Strip => DropzoneVariant::Strip }))
                        .on_drop(move |v: &Vec<SharedString>| cx.emit(BulkShipmentUploadEvent::Drop(v.iter().map(|s| s.to_string()).collect())))
                )
                .child(
                    upload_progress().label(copy::BU_UPLOADS()).files(props.files).progress(props.progress).states(props.states).labels(split(copy::BU_WORDS())).variant(UploadProgressVariant::Summary)
                )
                .child(
                    problems
                )
                .child(
                    data_table().label(copy::BU_PREVIEW()).columns(split(copy::BU_COLUMNS())).rows(props.rows).empty(copy::BU_EMPTY()).variant(DataTableVariant::Striped).size(Size::Small)
                )
                .child(
                    button().label(Prop::bind(move || SharedString::from(copy::BU_CREATE().replace("{n}", &props.rows.with(|r| r.len()).to_string()))))
                        .variant(ButtonVariant::Primary).disabled(Prop::bind(move || !props.errors.with(|e| e.is_empty()) || props.rows.with(|r| r.is_empty())))
                        .on_press(move || cx.emit(BulkShipmentUploadEvent::Create))
                )
        })
    })
}
