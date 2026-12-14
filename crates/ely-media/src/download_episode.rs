//! 2002 DownloadEpisode: keeping an episode offline: a download key with the file size, then the transfer with its speed and time left, then a saved stamp and a remove key. (compose 91068e5b)

use ely_nsh_base::{BadgeVariant, ButtonVariant, Size, StackVariant, UploadProgressVariant, badge, button, stack, upload_progress};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DownloadEpisode`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DownloadEpisodeProps {
    /// The episode.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The file size.
    #[prop(default)]
    pub weight: Prop<SharedString>,
    /// 0 not saved, 1 downloading, 2 saved, 3 failed.
    #[prop(default)]
    pub state: Prop<u32>,
    /// The share downloaded, 0 to 1.
    #[prop(default)]
    pub progress: Prop<f64>,
    /// Bytes a second.
    #[prop(default)]
    pub rate: Prop<f64>,
    /// Seconds left.
    #[prop(default)]
    pub eta: Prop<f64>,
    /// A stack or a summary.
    #[prop(default)]
    pub variant: Prop<DownloadEpisodeVariant>,
}

/// The looks of [`DownloadEpisode`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DownloadEpisodeVariant {
    /// A stack.
    #[default]
    Stack,
    /// A summary.
    Summary,
}

/// What a [`DownloadEpisode`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DownloadEpisodeEvent {
    /// The download key was pressed.
    Download,
    /// The download was cancelled.
    Cancel,
    /// A failed download was retried.
    Retry,
    /// The saved file was removed.
    Remove,
}

/// keeping an episode offline: a download key with the file size, then the transfer with its speed and time left, then a saved stamp and a remove key.
#[component]
pub fn DownloadEpisode(props: DownloadEpisodeProps, cx: Scope<DownloadEpisodeEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let pane = dynamic(move || match props.state.get() {
              0 => button().label(SharedString::from(copy::DE_DOWNLOAD().replace("{size}", &props.weight.get()))).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(DownloadEpisodeEvent::Download)).into_element(),
              2 => stack().variant(StackVariant::Row)
                .child(badge().label(copy::DE_SAVED()).announce(copy::DE_SAVED()).variant(BadgeVariant::Ink).size(Size::Small))
                .child(button().label(copy::DE_REMOVE()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(DownloadEpisodeEvent::Remove))).into_element(),
              s => upload_progress().label(copy::DE_LABEL()).files(vec![props.name.get()]).progress(vec![props.progress.get()]).states(vec![if s == 3 { 3 } else { 1 }]).rates(vec![props.rate.get()]).etas(vec![props.eta.get()]).labels(ely_nsh_base::copy::parts_n(copy::DE_WORDS(), 10).into_iter().map(SharedString::from).collect::<Vec<_>>())
                .variant(match props.variant.get() { DownloadEpisodeVariant::Stack => UploadProgressVariant::Stack, DownloadEpisodeVariant::Summary => UploadProgressVariant::Summary })
                .on_retry(move |_: &u32| cx.emit(DownloadEpisodeEvent::Retry)).on_cancel(move |_: &u32| cx.emit(DownloadEpisodeEvent::Cancel)).into_element(),
            });
            stack().variant(StackVariant::Column)
                .child(
                    pane
                )
        })
    })
}
