//! 1949 DataDownload: a copy of your data: what to include, the file format, the request key, then the file being prepared and a download key once it is ready. (compose 514165b9)

use ely_nsh_base::{ButtonVariant, CaptionVariant, CheckboxGroupVariant, ProgressBarVariant, SegmentedControlVariant, Size, StackVariant, button, caption, checkbox_group, progress_bar, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DataDownload`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DataDownloadProps {
    /// 0 not asked, 1 being prepared, 2 ready.
    #[prop(default)]
    pub state: Prop<u32>,
    /// How far it is prepared, 0 to 1.
    #[prop(default)]
    pub progress: Prop<f64>,
    /// A list or cards.
    #[prop(default)]
    pub variant: Prop<DataDownloadVariant>,
}

/// The looks of [`DataDownload`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DataDownloadVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`DataDownload`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DataDownloadEvent {
    /// A copy was asked for, of these parts.
    #[args(parts)]
    Request(Vec<String>),
    /// The ready copy was downloaded.
    Download,
}

/// a copy of your data: what to include, the file format, the request key, then the file being prepared and a download key once it is ready.
#[component]
pub fn DataDownload(props: DataDownloadProps, cx: Scope<DataDownloadEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let parts = signal(ely_nsh_base::copy::parts(copy::DD_PARTS()).into_iter().map(|p| p.to_string()).collect::<Vec<_>>());
            let stage = dynamic(move || match props.state.get() {
              0 => button().label(copy::DD_REQUEST()).variant(ButtonVariant::Primary).on_press(move || cx.emit(DataDownloadEvent::Request(parts.get_untracked()))).into_element(),
              1 => progress_bar().label(copy::DD_PREPARING()).value(props.progress.get()).format(copy::DD_SHARE()).variant(ProgressBarVariant::Scan).into_element(),
              _ => button().label(copy::DD_DOWNLOAD()).variant(ButtonVariant::Accent).on_press(move || cx.emit(DataDownloadEvent::Download)).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    checkbox_group().label(copy::DD_WHAT()).items(split(copy::DD_PARTS())).value(Prop::bind(move || parts.get().into_iter().map(SharedString::from).collect::<Vec<_>>()))
                        .variant(Prop::bind(move || match props.variant.get() { DataDownloadVariant::List => CheckboxGroupVariant::List, DataDownloadVariant::Card => CheckboxGroupVariant::Card }))
                        .on_change(move |v: &Vec<String>| parts.set(v.clone()))
                )
                .child(
                    segmented_control().label(copy::DD_FORMAT()).items(split(copy::DD_FORMATS())).value(0u32).size(Size::Small).variant(SegmentedControlVariant::Outline)
                )
                .child(
                    stage
                )
                .child(
                    caption().text(copy::DD_NOTE()).variant(CaptionVariant::Note)
                )
        })
    })
}
