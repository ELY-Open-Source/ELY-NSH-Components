//! 2085 KillFeed: who took down whom, newest on top, each line with the two players, the weapon, and the player's own lines marked. (compose d6285785)

use ely_nsh_base::{MessageBubbleVariant, SilkscreenLabelVariant, Size, StackVariant, message_bubble, silkscreen_label, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`KillFeed`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct KillFeedProps {
    /// Each line: who, whom and with what.
    #[prop(default)]
    pub lines: Prop<Vec<Vec<SharedString>>>,
    /// The player's name.
    #[prop(default)]
    pub me: Prop<SharedString>,
    /// A log or bubbles.
    #[prop(default)]
    pub variant: Prop<KillFeedVariant>,
}

/// The looks of [`KillFeed`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum KillFeedVariant {
    /// A log.
    #[default]
    Log,
    /// Bubbles.
    Bubbles,
}

/// who took down whom, newest on top, each line with the two players, the weapon, and the player's own lines marked.
#[component]
pub fn KillFeed(props: KillFeedProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let rows = dynamic(move || stack().variant(StackVariant::Column).children(props.lines.get().into_iter().map(move |l| {
              let at = |i: usize| l.get(i).cloned().unwrap_or_default();
              let mine = props.me.with(|m| !m.is_empty() && (at(0) == *m || at(1) == *m));
              message_bubble().size(Size::Small)
                .text(SharedString::from(copy::KF_LINE().replace("{who}", &at(0)).replace("{whom}", &at(1)).replace("{with}", &at(2))))
                .variant(match (mine, props.variant.get()) { (true, _) => MessageBubbleVariant::Outgoing, (false, KillFeedVariant::Log) => MessageBubbleVariant::System, (false, KillFeedVariant::Bubbles) => MessageBubbleVariant::Incoming })
                .into_element()
            }).collect::<Vec<_>>()).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    silkscreen_label().text(copy::KF_TITLE()).variant(SilkscreenLabelVariant::Rule).size(Size::Small)
                )
                .child(
                    rows
                )
        })
    })
}
