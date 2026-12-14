//! 0995 GradingQueue: the work waiting to be marked: tabs for to mark, marked and late with their counts, the submissions in the tab with who and when, the share marked, and a key to start on the next one. (compose 0ca0a536)

use ely_nsh_base::{ButtonVariant, ProgressBarVariant, SegmentedNavVariant, Size, StackVariant, button, list, progress_bar, segmented_nav, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GradingQueue`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GradingQueueProps {
    /// Who handed each in.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// What each is and when it came in.
    #[prop(default)]
    pub works: Prop<Vec<SharedString>>,
    /// Each one's state: 0 to mark, 1 marked, 2 late.
    #[prop(default)]
    pub states: Prop<Vec<u32>>,
    /// Strip or open tabs.
    #[prop(default)]
    pub variant: Prop<GradingQueueVariant>,
}

/// The looks of [`GradingQueue`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GradingQueueVariant {
    /// A strip.
    #[default]
    Strip,
    /// Open.
    Open,
}

/// What a [`GradingQueue`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GradingQueueEvent {
    /// A submission was opened, by index in the full list.
    #[args(submission)]
    Open(u32),
    /// Marking the next one was asked for.
    Next,
}

/// the work waiting to be marked: tabs for to mark, marked and late with their counts, the submissions in the tab with who and when, the share marked, and a key to start on the next one.
#[component]
pub fn GradingQueue(props: GradingQueueProps, cx: Scope<GradingQueueEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let tab = signal(0u32);
            let keep = move || props.states.with(|s| (0..s.len()).filter(|i| s[*i] == tab.get()).collect::<Vec<_>>());
            let counts = move || props.states.with(|s| (0..3u32).map(|k| SharedString::from(s.iter().filter(|x| **x == k).count().to_string())).collect::<Vec<_>>());
            let share = move || props.states.with(|s| if s.is_empty() { 0.0 } else { s.iter().filter(|x| **x == 1).count() as f64 / s.len() as f64 * 100.0 });
            stack().variant(StackVariant::Column)
                .child(
                    segmented_nav().label(copy::GQ_TABS()).items(split(copy::GQ_TAB_NAMES())).counts(Prop::bind(counts)).current(Prop::bind(move || tab.get())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { GradingQueueVariant::Strip => SegmentedNavVariant::Strip, GradingQueueVariant::Open => SegmentedNavVariant::Open }))
                        .on_change(move |i: &u32| tab.set(*i))
                )
                .child(
                    progress_bar().label(copy::GQ_MARKED()).value(Prop::bind(share)).format(copy::GQ_FORMAT()).variant(ProgressBarVariant::Fill).size(Size::Small)
                )
                .child(
                    list().label(copy::GQ_LABEL()).empty(copy::GQ_EMPTY())
                        .items(Prop::bind(move || { let k = keep(); props.names.with(|n| k.iter().filter_map(|i| n.get(*i).cloned()).collect::<Vec<_>>()) }))
                        .descriptions(Prop::bind(move || { let k = keep(); props.works.with(|w| k.iter().filter_map(|i| w.get(*i).cloned()).collect::<Vec<_>>()) }))
                        .on_select(move |i: &u32| { if let Some(at) = keep().get(*i as usize) { cx.emit(GradingQueueEvent::Open(*at as u32)) } })
                )
                .child(
                    button().label(copy::GQ_NEXT()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || props.states.with(|s| !s.contains(&0)))).on_press(move || cx.emit(GradingQueueEvent::Next))
                )
        })
    })
}
