//! 2122 QuestLog: the quest log: main, side and finished quests with their counts, the quests in the chosen group, the chosen one's account, and a key to track it. (compose d6285785)

use ely_nsh_base::{ButtonVariant, ListVariant, SegmentedNavVariant, StackVariant, TextVariant, button, list, segmented_nav, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`QuestLog`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct QuestLogProps {
    /// Each quest's group: 0 main, 1 side, 2 finished.
    #[prop(default)]
    pub groups: Prop<Vec<u32>>,
    /// The quests.
    #[prop(default)]
    pub quests: Prop<Vec<SharedString>>,
    /// What each quest asks.
    #[prop(default)]
    pub accounts: Prop<Vec<SharedString>>,
    /// A strip or open tabs.
    #[prop(default)]
    pub variant: Prop<QuestLogVariant>,
}

/// The looks of [`QuestLog`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum QuestLogVariant {
    /// A strip.
    #[default]
    Strip,
    /// Open tabs.
    Open,
}

/// What a [`QuestLog`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum QuestLogEvent {
    /// A quest was tracked.
    #[args(quest)]
    Track(u32),
}

/// the quest log: main, side and finished quests with their counts, the quests in the chosen group, the chosen one's account, and a key to track it.
#[component]
pub fn QuestLog(props: QuestLogProps, cx: Scope<QuestLogEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let group = signal(0u32);
            let chosen = signal(u32::MAX);
            let shown = move || props.groups.with(|g| g.iter().enumerate().filter(|(_, x)| **x == group.get()).map(|(i, _)| i as u32).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    segmented_nav().label(copy::QL_TITLE()).items(split(copy::QL_GROUPS())).current(Prop::bind(move || group.get()))
                        .counts(Prop::bind(move || (0..3u32).map(|k| SharedString::from(props.groups.with(|g| g.iter().filter(|x| **x == k).count()).to_string())).collect::<Vec<_>>()))
                        .variant(Prop::bind(move || match props.variant.get() { QuestLogVariant::Strip => SegmentedNavVariant::Strip, QuestLogVariant::Open => SegmentedNavVariant::Open }))
                        .on_change(move |i: &u32| { group.set(*i); chosen.set(u32::MAX) })
                )
                .child(
                    list().label(copy::QL_TITLE()).empty(copy::QL_EMPTY()).variant(ListVariant::Rows)
                        .items(Prop::bind(move || shown().into_iter().map(|i| props.quests.with(|q| q.get(i as usize).cloned().unwrap_or_default())).collect::<Vec<_>>()))
                        .on_select(move |k: &u32| chosen.set(shown().get(*k as usize).copied().unwrap_or(u32::MAX)))
                )
                .child(
                    text().text(Prop::bind(move || props.accounts.with(|a| a.get(chosen.get() as usize).cloned().unwrap_or_default()))).variant(TextVariant::Muted)
                )
                .child(
                    button().label(copy::QL_TRACK()).variant(ButtonVariant::Outline).disabled(Prop::bind(move || chosen.get() == u32::MAX)).on_press(move || cx.emit(QuestLogEvent::Track(chosen.get_untracked())))
                )
        })
    })
}
