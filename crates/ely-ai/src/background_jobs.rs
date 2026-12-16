//! 2563 BackgroundJobs: jobs the agent runs in the background: how many are running, then each job with its state, progress and time left, to retry or cancel. (compose 20975926)

use ely_nsh_base::{HeadingVariant, StackVariant, UploadProgressVariant, heading, stack, upload_progress};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BackgroundJobs`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BackgroundJobsProps {
    /// Each job.
    #[prop(default)]
    pub jobs: Prop<Vec<SharedString>>,
    /// How far each is, 0 to 1.
    #[prop(default)]
    pub progress: Prop<Vec<f64>>,
    /// 0 queued, 1 running, 2 done, 3 failed.
    #[prop(default)]
    pub states: Prop<Vec<u32>>,
    /// Seconds left for each.
    #[prop(default)]
    pub etas: Prop<Vec<f64>>,
    /// A stack or a summary.
    #[prop(default)]
    pub variant: Prop<BackgroundJobsVariant>,
}

/// The looks of [`BackgroundJobs`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BackgroundJobsVariant {
    /// A stack.
    #[default]
    Stack,
    /// A summary.
    Summary,
}

/// What a [`BackgroundJobs`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BackgroundJobsEvent {
    /// A job was retried.
    #[args(job)]
    Retry(u32),
    /// A job was cancelled.
    #[args(job)]
    Cancel(u32),
}

/// jobs the agent runs in the background: how many are running, then each job with its state, progress and time left, to retry or cancel.
#[component]
pub fn BackgroundJobs(props: BackgroundJobsProps, cx: Scope<BackgroundJobsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::BJ_TITLE()).variant(HeadingVariant::Section)
                        .index(Prop::bind(move || SharedString::from(copy::BJ_RUNNING().replace("{n}", &props.states.with(|s| s.iter().filter(|&&x| x == 1).count()).to_string()))))
                )
                .child(
                    upload_progress().label(copy::BJ_TITLE()).files(props.jobs).progress(props.progress).states(props.states).etas(props.etas).labels(ely_nsh_base::copy::parts_n(copy::BJ_WORDS(), 10).into_iter().map(SharedString::from).collect::<Vec<_>>())
                        .variant(Prop::bind(move || match props.variant.get() { BackgroundJobsVariant::Stack => UploadProgressVariant::Stack, BackgroundJobsVariant::Summary => UploadProgressVariant::Summary }))
                        .on_retry(move |i: &u32| cx.emit(BackgroundJobsEvent::Retry(*i)))
                        .on_cancel(move |i: &u32| cx.emit(BackgroundJobsEvent::Cancel(*i)))
                )
        })
    })
}
