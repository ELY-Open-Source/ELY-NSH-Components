//! 1132 DataExportPanel: taking a workspace's data out: the sets ticked, a format and a date span, an export key, and the exports in progress with their share done. (compose ffc44666)

use ely_nsh_base::{ButtonVariant, DatePickerVariant, Size, StackVariant, UploadProgressVariant, button, checkbox_group, date_picker, segmented_control, stack, upload_progress};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DataExportPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DataExportPanelProps {
    /// The data sets.
    #[prop(default)]
    pub sets: Prop<Vec<SharedString>>,
    /// The exports under way or done.
    #[prop(default)]
    pub files: Prop<Vec<SharedString>>,
    /// Each export's share done, 0 to 1.
    #[prop(default)]
    pub progress: Prop<Vec<f64>>,
    /// Each export's state: 0 queued, 1 running, 2 done, 3 failed.
    #[prop(default)]
    pub states: Prop<Vec<u32>>,
    /// Exports stacked or summed up.
    #[prop(default)]
    pub variant: Prop<DataExportPanelVariant>,
}

/// The looks of [`DataExportPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DataExportPanelVariant {
    /// Stacked.
    #[default]
    Stack,
    /// Summed up.
    Summary,
}

/// What a [`DataExportPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DataExportPanelEvent {
    /// An export was started.
    #[args(sets, format, span)]
    Export(Vec<String>, u32, String),
    /// An export was stopped.
    #[args(export_index)]
    Cancel(u32),
}

/// taking a workspace's data out: the sets ticked, a format and a date span, an export key, and the exports in progress with their share done.
#[component]
pub fn DataExportPanel(props: DataExportPanelProps, cx: Scope<DataExportPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let sets = signal(Vec::<String>::new());
            let format = signal(0u32);
            let span = signal(String::new());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    checkbox_group().label(copy::DE_SETS()).items(props.sets).value(Prop::bind(move || sets.get().into_iter().map(SharedString::from).collect::<Vec<_>>())).size(Size::Small).on_change(move |v: &Vec<String>| sets.set(v.clone()))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            segmented_control().label(copy::DE_FORMAT()).items(split(copy::DE_FORMATS())).value(Prop::bind(move || format.get())).size(Size::Small).on_change(move |i: &u32| format.set(*i))
                        )
                        .child(
                            date_picker().label(copy::DE_SPAN()).keys(split(copy::DE_KEYS())).weekdays(split(copy::DE_WEEKDAYS())).months(split(copy::DE_MONTHS())).variant(DatePickerVariant::Range).size(Size::Small).on_change(move |v: &String| span.set(v.clone()))
                        )
                )
                .child(
                    button().label(copy::DE_EXPORT()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || sets.get().is_empty())).on_press(move || cx.emit(DataExportPanelEvent::Export(sets.get(), format.get(), span.get())))
                )
                .child(
                    upload_progress().label(copy::DE_RUNS()).files(props.files).progress(props.progress).states(props.states).labels(ely_nsh_base::copy::parts_n(copy::DE_RUN_WORDS(), 10).into_iter().map(SharedString::from).collect::<Vec<_>>())
                        .rates(Prop::bind(move || vec![0.0; props.files.with(|f| f.len())])).etas(Prop::bind(move || vec![0.0; props.files.with(|f| f.len())]))
                        .variant(Prop::bind(move || match props.variant.get() { DataExportPanelVariant::Stack => UploadProgressVariant::Stack, DataExportPanelVariant::Summary => UploadProgressVariant::Summary }))
                        .on_cancel(move |i: &u32| cx.emit(DataExportPanelEvent::Cancel(*i)))
                )
        })
    })
}
