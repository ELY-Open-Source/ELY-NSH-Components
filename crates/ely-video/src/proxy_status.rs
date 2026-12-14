//! 1428 ProxyStatus: the proxies being made: each clip with its share done, speed and time left, and a switch to edit on proxies. (compose dd463052)

use ely_nsh_base::{Size, StackVariant, UploadProgressVariant, stack, switch, upload_progress};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ProxyStatus`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ProxyStatusProps {
    /// The clips.
    #[prop(default)]
    pub clips: Prop<Vec<SharedString>>,
    /// Each proxy's share done, 0 to 1.
    #[prop(default)]
    pub progress: Prop<Vec<f64>>,
    /// Each proxy: 0 queued, 1 making, 2 done, 3 failed.
    #[prop(default)]
    pub states: Prop<Vec<u32>>,
    /// Each proxy's speed in bytes a second.
    #[prop(default)]
    pub rates: Prop<Vec<f64>>,
    /// Each proxy's seconds left.
    #[prop(default)]
    pub etas: Prop<Vec<f64>>,
    /// The edit uses proxies.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// A stack or summary.
    #[prop(default)]
    pub variant: Prop<ProxyStatusVariant>,
}

/// The looks of [`ProxyStatus`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ProxyStatusVariant {
    /// Each proxy.
    #[default]
    Stack,
    /// A summary.
    Summary,
}

/// What a [`ProxyStatus`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ProxyStatusEvent {
    /// Using proxies was switched.
    #[args(on)]
    Use(bool),
    /// A failed proxy was retried.
    #[args(clip)]
    Retry(u32),
    /// A proxy was cancelled.
    #[args(clip)]
    Cancel(u32),
}

/// the proxies being made: each clip with its share done, speed and time left, and a switch to edit on proxies.
#[component]
pub fn ProxyStatus(props: ProxyStatusProps, cx: Scope<ProxyStatusEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    switch().label(copy::PX_USE()).hint(copy::PX_HINT()).on(copy::PX_ON()).off(copy::PX_OFF()).checked(props.checked).size(Size::Small).on_change(move |v: &bool| cx.emit(ProxyStatusEvent::Use(*v)))
                )
                .child(
                    upload_progress().label(copy::PX_QUEUE()).files(props.clips).progress(props.progress).states(props.states).rates(props.rates).etas(props.etas).labels(ely_nsh_base::copy::parts_n(copy::PX_WORDS(), 10).into_iter().map(SharedString::from).collect::<Vec<_>>())
                        .variant(Prop::bind(move || match props.variant.get() { ProxyStatusVariant::Stack => UploadProgressVariant::Stack, ProxyStatusVariant::Summary => UploadProgressVariant::Summary }))
                        .on_retry(move |i: &u32| cx.emit(ProxyStatusEvent::Retry(*i)))
                        .on_cancel(move |i: &u32| cx.emit(ProxyStatusEvent::Cancel(*i)))
                )
        })
    })
}
