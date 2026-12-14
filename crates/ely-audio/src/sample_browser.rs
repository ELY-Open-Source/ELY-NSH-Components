//! 1343 SampleBrowser: samples on disk to audition: the list of samples with their length, the chosen sample's wave, and keys to play it or use it. (compose 39f40aa2)

use ely_nsh_base::{ListVariant, Size, SparklineVariant, StackVariant, button_group, list, sparkline, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SampleBrowser`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SampleBrowserProps {
    /// The sample names.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each sample's length, as shown.
    #[prop(default)]
    pub lengths: Prop<Vec<SharedString>>,
    /// Each sample's peaks, 0 to 1.
    #[prop(default)]
    pub peaks: Prop<Vec<Vec<f32>>>,
    /// Rows or index list.
    #[prop(default)]
    pub variant: Prop<SampleBrowserVariant>,
}

/// The looks of [`SampleBrowser`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SampleBrowserVariant {
    /// Rows.
    #[default]
    Rows,
    /// A numbered list.
    Index,
}

/// What a [`SampleBrowser`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SampleBrowserEvent {
    /// A sample was played.
    #[args(sample)]
    Preview(u32),
    /// A sample was put on the track.
    #[args(sample)]
    Use(u32),
}

/// samples on disk to audition: the list of samples with their length, the chosen sample's wave, and keys to play it or use it.
#[component]
pub fn SampleBrowser(props: SampleBrowserProps, cx: Scope<SampleBrowserEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = signal(0u32);
            let wave = dynamic(move || { let k = at.get() as usize; sparkline().label(props.names.with(|n| n.get(k).cloned().unwrap_or_default())).values(props.peaks.with(|p| p.get(k).map(|v| v.iter().map(|x| *x as f64).collect::<Vec<_>>()).unwrap_or_default())).variant(SparklineVariant::Bars).size(Size::Large).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    list().label(copy::SB_LIST()).items(props.names).descriptions(props.lengths).empty(copy::SB_EMPTY()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { SampleBrowserVariant::Rows => ListVariant::Rows, SampleBrowserVariant::Index => ListVariant::Index }))
                        .on_select(move |i: &u32| at.set(*i))
                )
                .child(
                    wave
                )
                .child(
                    button_group().label(copy::SB_ACTIONS()).items(split(copy::SB_KEYS())).size(Size::Small).on_press(move |k: &u32| cx.emit(if *k == 0 { SampleBrowserEvent::Preview(at.get()) } else { SampleBrowserEvent::Use(at.get()) }))
                )
        })
    })
}
