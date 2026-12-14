//! 1381 StemExport: exporting each part of the song as its own file: the stems to include, the format, the progress, and the export key. (compose 39f40aa2)

use ely_nsh_base::{CheckboxGroupVariant, LoadingButtonVariant, ProgressBarVariant, Size, StackVariant, checkbox_group, loading_button, progress_bar, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`StemExport`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StemExportProps {
    /// The stems.
    #[prop(default)]
    pub stems: Prop<Vec<SharedString>>,
    /// The stems to export.
    #[prop(default)]
    pub chosen: Prop<Vec<SharedString>>,
    /// The file formats.
    #[prop(default)]
    pub formats: Prop<Vec<SharedString>>,
    /// The export so far, 0 to 1.
    #[prop(default)]
    pub progress: Prop<f64>,
    /// An export runs.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// List or card stems.
    #[prop(default)]
    pub variant: Prop<StemExportVariant>,
}

/// The looks of [`StemExport`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StemExportVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`StemExport`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StemExportEvent {
    /// The stems chosen changed.
    #[args(stems)]
    Change(Vec<String>),
    /// Export was pressed.
    #[args(format)]
    Export(u32),
}

/// exporting each part of the song as its own file: the stems to include, the format, the progress, and the export key.
#[component]
pub fn StemExport(props: StemExportProps, cx: Scope<StemExportEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let format = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    checkbox_group().label(copy::SX_STEMS()).items(props.stems).value(props.chosen).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { StemExportVariant::List => CheckboxGroupVariant::List, StemExportVariant::Card => CheckboxGroupVariant::Card }))
                        .on_change(move |v: &Vec<String>| cx.emit(StemExportEvent::Change(v.clone())))
                )
                .child(
                    segmented_control().label(copy::SX_FORMAT()).items(props.formats).value(Prop::bind(move || format.get())).size(Size::Small).on_change(move |i: &u32| format.set(*i))
                )
                .child(
                    progress_bar().label(copy::SX_PROGRESS()).value(props.progress).format(copy::SX_PERCENT()).variant(ProgressBarVariant::Cells).size(Size::Small)
                )
                .child(
                    loading_button().label(copy::SX_GO()).loading(props.loading).variant(LoadingButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(StemExportEvent::Export(format.get())))
                )
        })
    })
}
