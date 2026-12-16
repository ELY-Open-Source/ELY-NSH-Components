//! 2413 ServiceDirectory: the services guide: topics as tabs with their counts, and the services under the chosen topic with a line each, to open. (compose 5fb7f096)

use ely_nsh_base::{ListVariant, SegmentedNavVariant, StackVariant, list, segmented_nav, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ServiceDirectory`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ServiceDirectoryProps {
    /// The topics.
    #[prop(default)]
    pub topics: Prop<Vec<SharedString>>,
    /// The services.
    #[prop(default)]
    pub services: Prop<Vec<SharedString>>,
    /// A line on each service.
    #[prop(default)]
    pub notes: Prop<Vec<SharedString>>,
    /// Each service's topic.
    #[prop(default)]
    pub groups: Prop<Vec<u32>>,
    /// Rows or an index.
    #[prop(default)]
    pub variant: Prop<ServiceDirectoryVariant>,
}

/// The looks of [`ServiceDirectory`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ServiceDirectoryVariant {
    /// Rows.
    #[default]
    Rows,
    /// An index.
    Index,
}

/// What a [`ServiceDirectory`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ServiceDirectoryEvent {
    /// A service was opened.
    #[args(service)]
    Open(u32),
}

/// the services guide: topics as tabs with their counts, and the services under the chosen topic with a line each, to open.
#[component]
pub fn ServiceDirectory(props: ServiceDirectoryProps, cx: Scope<ServiceDirectoryEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let topic = signal(0u32);
            let shown = move || props.groups.with(|g| g.iter().enumerate().filter(|(_, t)| **t == topic.get()).map(|(i, _)| i).collect::<Vec<_>>());
            let pick = |v: &Vec<SharedString>, ix: Vec<usize>| ix.into_iter().map(|i| v.get(i).cloned().unwrap_or_default()).collect::<Vec<_>>();
            let counts = move || props.topics.with(|t| (0..t.len()).map(|k| SharedString::from(props.groups.with(|g| g.iter().filter(|x| **x as usize == k).count()).to_string())).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    segmented_nav().label(copy::SD_TOPICS()).items(props.topics).counts(Prop::bind(counts)).current(Prop::bind(move || topic.get())).variant(SegmentedNavVariant::Open)
                        .on_change(move |i: &u32| topic.set(*i))
                )
                .child(
                    list().label(copy::SD_SERVICES()).items(Prop::bind(move || props.services.with(|s| pick(s, shown())))).descriptions(Prop::bind(move || props.notes.with(|n| pick(n, shown())))).empty(copy::SD_EMPTY())
                        .variant(Prop::bind(move || match props.variant.get() { ServiceDirectoryVariant::Rows => ListVariant::Rows, ServiceDirectoryVariant::Index => ListVariant::Index }))
                        .on_select(move |i: &u32| if let Some(n) = shown().get(*i as usize) { cx.emit(ServiceDirectoryEvent::Open(*n as u32)) })
                )
        })
    })
}
