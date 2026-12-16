//! 1131 DataImportWizard: bringing records in from a file in steps: the file dropped, each of its columns matched to a field, then a count of rows to import and the rows that will be skipped and why. (compose ffc44666)

use ely_nsh_base::{DropzoneVariant, FormWizardVariant, Size, StackVariant, TextVariant, dropdown_menu, dropzone, form_wizard, kpi_strip, list, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DataImportWizard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DataImportWizardProps {
    /// The file taken; empty before one is dropped.
    #[prop(default)]
    pub file: Prop<SharedString>,
    /// The file's columns.
    #[prop(default)]
    pub columns: Prop<Vec<SharedString>>,
    /// The fields a column can fill.
    #[prop(default)]
    pub fields: Prop<Vec<SharedString>>,
    /// The rows in the file.
    #[prop(default)]
    pub rows: Prop<u32>,
    /// The rows that will be skipped, each with why.
    #[prop(default)]
    pub skipped: Prop<Vec<SharedString>>,
    /// Stops or numbered steps.
    #[prop(default)]
    pub variant: Prop<DataImportWizardVariant>,
}

/// The looks of [`DataImportWizard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DataImportWizardVariant {
    /// Stops.
    #[default]
    Stops,
    /// Numbered.
    Numbered,
}

/// What a [`DataImportWizard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DataImportWizardEvent {
    /// Files were dropped.
    #[args(files)]
    Drop(Vec<String>),
    /// Importing was confirmed: the field each column fills.
    #[args(mapping)]
    Import(Vec<u32>),
}

/// bringing records in from a file in steps: the file dropped, each of its columns matched to a field, then a count of rows to import and the rows that will be skipped and why.
#[component]
pub fn DataImportWizard(props: DataImportWizardProps, cx: Scope<DataImportWizardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let step = signal(0u32);
            let mapping = signal(Vec::<u32>::new());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let map = move || { let n = props.columns.with(|c| c.len()); let mut m = mapping.get(); m.resize(n, 0); m };
            let pane = dynamic(move || match step.get() {
                0 => stack().variant(StackVariant::Column)
                    .child(dropzone().label(copy::DI_FILE()).labels(split(copy::DI_DROP_WORDS())).accept(vec![SharedString::from("csv"), SharedString::from("xlsx")]).variant(DropzoneVariant::Plate)
                        .on_drop(move |v: &Vec<SharedString>| cx.emit(DataImportWizardEvent::Drop(v.iter().map(|s| s.to_string()).collect()))))
                    .child(text().text(props.file.get()).variant(TextVariant::Muted))
                    .into_element(),
                1 => stack().variant(StackVariant::Column).children(props.columns.get().into_iter().enumerate().map(|(i, col)| {
                    dropdown_menu().label(col).trigger(copy::DI_PICK()).items(props.fields.get()).value(map()[i]).checked(copy::DI_CHECKED()).size(Size::Small)
                        .on_change(move |f: &u32| { let mut m = map(); m[i] = *f; mapping.set(m) }) })).into_element(),
                _ => stack().variant(StackVariant::Column)
                    .child(kpi_strip().label(copy::DI_SUMMARY()).items(split(copy::DI_COUNTS())).values(vec![SharedString::from(props.rows.get().saturating_sub(props.skipped.with(|s| s.len()) as u32).to_string()), SharedString::from(props.skipped.with(|s| s.len()).to_string())]))
                    .child(list().label(copy::DI_SKIPPED()).items(props.skipped.get()).empty(copy::DI_NONE()).size(Size::Small))
                    .into_element(),
            });
            form_wizard().steps(split(copy::DI_STEPS())).value(Prop::bind(move || step.get())).next(copy::DI_NEXT()).back(copy::DI_BACK()).finish(copy::DI_FINISH()).step_label(copy::DI_STEP())
                .variant(Prop::bind(move || match props.variant.get() { DataImportWizardVariant::Stops => FormWizardVariant::Stops, DataImportWizardVariant::Numbered => FormWizardVariant::Numbered }))
                .on_change(move |i: &u32| step.set(*i))
                .on_finish(move || cx.emit(DataImportWizardEvent::Import(map())))
                .child(
                    pane
                )
        })
    })
}
