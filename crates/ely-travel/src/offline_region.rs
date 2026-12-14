//! 1821 OfflineRegion: maps kept for use offline: each region's download with its bar and state, a retry or cancel, and how much storage they take. (compose f117ead0)

use ely_nsh_base::{ProgressBarVariant, StackVariant, UploadProgressVariant, progress_bar, stack, upload_progress};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`OfflineRegion`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct OfflineRegionProps {
    /// The regions.
    #[prop(default)]
    pub regions: Prop<Vec<SharedString>>,
    /// Each region's share downloaded, 0 to 1.
    #[prop(default)]
    pub progress: Prop<Vec<f64>>,
    /// Each region's state: 0 queued, 1 downloading, 2 done, 3 failed.
    #[prop(default)]
    pub states: Prop<Vec<u32>>,
    /// Storage used, 0 to 100.
    #[prop(default)]
    pub used: Prop<f64>,
    /// A stack or a summary.
    #[prop(default)]
    pub variant: Prop<OfflineRegionVariant>,
}

/// The looks of [`OfflineRegion`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OfflineRegionVariant {
    /// A stack.
    #[default]
    Stack,
    /// A summary.
    Summary,
}

/// What a [`OfflineRegion`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OfflineRegionEvent {
    /// Retry was pressed.
    #[args(region)]
    Retry(u32),
    /// Cancel was pressed.
    #[args(region)]
    Cancel(u32),
}

/// maps kept for use offline: each region's download with its bar and state, a retry or cancel, and how much storage they take.
#[component]
pub fn OfflineRegion(props: OfflineRegionProps, cx: Scope<OfflineRegionEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    upload_progress().label(copy::OR_LABEL()).files(props.regions).progress(props.progress).states(props.states).labels(ely_nsh_base::copy::parts_n(copy::OR_WORDS(), 10).into_iter().map(SharedString::from).collect::<Vec<_>>())
                        .variant(Prop::bind(move || match props.variant.get() { OfflineRegionVariant::Stack => UploadProgressVariant::Stack, OfflineRegionVariant::Summary => UploadProgressVariant::Summary }))
                        .on_retry(move |i: &u32| cx.emit(OfflineRegionEvent::Retry(*i))).on_cancel(move |i: &u32| cx.emit(OfflineRegionEvent::Cancel(*i)))
                )
                .child(
                    progress_bar().label(copy::OR_STORAGE()).value(props.used).format(copy::OR_USED()).variant(ProgressBarVariant::Cells)
                )
        })
    })
}
