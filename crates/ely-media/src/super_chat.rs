//! 2036 SuperChat: a paid message in a live chat: the amount band in a colour that grows with the sum, the sender and message, and how long it stays pinned. (compose 91068e5b)

use ely_nsh_base::{BadgeVariant, ButtonVariant, CaptionVariant, MessageBubbleVariant, ProgressBarVariant, Size, StackVariant, badge, button, caption, message_bubble, progress_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SuperChat`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SuperChatProps {
    /// Who paid.
    #[prop(default)]
    pub sender: Prop<SharedString>,
    /// What they paid.
    #[prop(default)]
    pub amount: Prop<SharedString>,
    /// Their message.
    #[prop(default)]
    pub message: Prop<SharedString>,
    /// The tier of the sum, 0 to 3.
    #[prop(default)]
    pub level: Prop<u32>,
    /// The share of its pinned time left, 0 to 1.
    #[prop(default)]
    pub pinned: Prop<f64>,
    /// A card or a row.
    #[prop(default)]
    pub variant: Prop<SuperChatVariant>,
}

/// The looks of [`SuperChat`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SuperChatVariant {
    /// A card.
    #[default]
    Card,
    /// A row.
    Row,
}

/// What a [`SuperChat`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SuperChatEvent {
    /// The thank key was pressed.
    Thank,
}

/// a paid message in a live chat: the amount band in a colour that grows with the sum, the sender and message, and how long it stays pinned.
#[component]
pub fn SuperChat(props: SuperChatProps, cx: Scope<SuperChatEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            badge().label(props.amount).size(Size::Small)
                                .announce(Prop::bind(move || SharedString::from(copy::SX_ANNOUNCE().replace("{amount}", &props.amount.get()).replace("{name}", &props.sender.get()))))
                                .variant(Prop::bind(move || match props.level.get() { 0 => BadgeVariant::Outline, 1 => BadgeVariant::Ink, 2 => BadgeVariant::Accent, _ => BadgeVariant::Live }))
                        )
                        .child(
                            caption().variant(CaptionVariant::Note).text(Prop::bind(move || split(copy::SX_TIERS()).get(props.level.get().min(3) as usize).cloned().unwrap_or_default()))
                        )
                )
                .child(
                    message_bubble().author(props.sender).text(props.message).variant(MessageBubbleVariant::Incoming)
                )
                .child(
                    progress_bar().label(copy::SX_PINNED()).format("").size(Size::Small).value(Prop::bind(move || props.pinned.get().clamp(0.0, 1.0) * 100.0))
                        .variant(Prop::bind(move || match props.variant.get() { SuperChatVariant::Card => ProgressBarVariant::Fill, SuperChatVariant::Row => ProgressBarVariant::Cells }))
                )
                .child(
                    button().label(copy::SX_THANK()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(SuperChatEvent::Thank))
                )
        })
    })
}
