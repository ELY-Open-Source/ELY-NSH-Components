//! 1907 ModeratorTools: what a moderator can do to one member: warn, time out for a chosen span, kick after a question, and ban by holding the key. (compose 514165b9)

use ely_nsh_base::{ButtonVariant, HoldButtonVariant, InlineConfirmVariant, PanelVariant, SegmentedControlVariant, Size, StackVariant, button, hold_button, inline_confirm, panel, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ModeratorTools`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ModeratorToolsProps {
    /// The member acted on.
    #[prop(default)]
    pub member: Prop<SharedString>,
    /// Ruled or inset panel.
    #[prop(default)]
    pub variant: Prop<ModeratorToolsVariant>,
}

/// The looks of [`ModeratorTools`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ModeratorToolsVariant {
    /// A ruled panel.
    #[default]
    Ruled,
    /// An inset panel.
    Inset,
}

/// What a [`ModeratorTools`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ModeratorToolsEvent {
    /// The member was warned.
    Warn,
    /// The member was timed out: 0 10 minutes, 1 1 hour, 2 1 day, 3 1 week.
    #[args(span)]
    Timeout(u32),
    /// The member was kicked.
    Kick,
    /// The member was banned.
    Ban,
}

/// what a moderator can do to one member: warn, time out for a chosen span, kick after a question, and ban by holding the key.
#[component]
pub fn ModeratorTools(props: ModeratorToolsProps, cx: Scope<ModeratorToolsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let span = signal(0u32);
            panel().meta(copy::MT_META())
                .title(Prop::bind(move || SharedString::from(copy::MT_TITLE().replace("{name}", &props.member.get()))))
                .variant(Prop::bind(move || match props.variant.get() { ModeratorToolsVariant::Ruled => PanelVariant::Ruled, ModeratorToolsVariant::Inset => PanelVariant::Inset }))
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            button().label(copy::MT_WARN()).variant(ButtonVariant::Outline).on_press(move || cx.emit(ModeratorToolsEvent::Warn))
                        )
                        .child(
                            stack().variant(StackVariant::Row)
                                .child(
                                    segmented_control().label(copy::MT_SPAN()).items(split(copy::MT_SPANS())).value(span).size(Size::Small).variant(SegmentedControlVariant::Outline)
                                        .on_change(move |i: &u32| span.set(*i))
                                )
                                .child(
                                    button().label(copy::MT_TIMEOUT()).variant(ButtonVariant::Accent).size(Size::Small).on_press(move || cx.emit(ModeratorToolsEvent::Timeout(span.get_untracked())))
                                )
                        )
                        .child(
                            inline_confirm().action(copy::MT_KICK()).prompt(copy::MT_KICK_ASK()).confirm(copy::MT_KICK_YES()).cancel(copy::MT_CANCEL()).done(copy::MT_KICKED()).variant(InlineConfirmVariant::Danger)
                                .on_confirm(move || cx.emit(ModeratorToolsEvent::Kick))
                        )
                        .child(
                            hold_button().label(copy::MT_BAN()).variant(HoldButtonVariant::Emergency).on_confirm(move || cx.emit(ModeratorToolsEvent::Ban))
                        )
                )
        })
    })
}
