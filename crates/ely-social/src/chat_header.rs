//! 1844 ChatHeader: the top of a chat: a back key, the other side's avatar, name and status lamp, and call, video and more keys. (compose 514165b9)

use ely_nsh_base::{AvatarVariant, HeadingVariant, IconButtonVariant, IconGlyph, Size, StackVariant, StatusDotVariant, avatar, heading, icon_button, stack, status_dot, toolbar};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ChatHeader`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ChatHeaderProps {
    /// Who the chat is with.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Their photo; empty shows initials.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// Their status: 0 online, 1 away, 2 busy, 3 offline.
    #[prop(default)]
    pub presence: Prop<u32>,
    /// A square or round avatar.
    #[prop(default)]
    pub variant: Prop<ChatHeaderVariant>,
}

/// The looks of [`ChatHeader`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ChatHeaderVariant {
    /// A square avatar.
    #[default]
    Square,
    /// A round avatar.
    Round,
}

/// What a [`ChatHeader`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ChatHeaderEvent {
    /// The back key was pressed.
    Back,
    /// A key was pressed: 0 call, 1 video, 2 more.
    #[args(tool)]
    Tool(u32),
}

/// the top of a chat: a back key, the other side's avatar, name and status lamp, and call, video and more keys.
#[component]
pub fn ChatHeader(props: ChatHeaderProps, cx: Scope<ChatHeaderEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Row)
                .child(
                    icon_button().glyph(IconGlyph::Previous).label(copy::CH_BACK()).variant(IconButtonVariant::Quiet).on_press(move || cx.emit(ChatHeaderEvent::Back))
                )
                .child(
                    avatar().name(props.name).src(props.src).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { ChatHeaderVariant::Square => AvatarVariant::Square, ChatHeaderVariant::Round => AvatarVariant::Round }))
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            heading().text(props.name).variant(HeadingVariant::Section)
                        )
                        .child(
                            status_dot().size(Size::Small).label(Prop::bind(move || SharedString::from(ely_nsh_base::copy::parts(copy::CH_STATES()).into_iter().nth(props.presence.get().min(3) as usize).unwrap_or_default())))
                                .variant(Prop::bind(move || match props.presence.get() { 0 => StatusDotVariant::Online, 1 => StatusDotVariant::Idle, 2 => StatusDotVariant::Busy, _ => StatusDotVariant::Offline }))
                        )
                )
                .child(
                    toolbar().label(copy::CH_TOOLS_LABEL()).tools(split(copy::CH_TOOLS())).glyphs(vec![IconGlyph::Mic, IconGlyph::Camera, IconGlyph::More]).groups(split(copy::CH_GROUP())).members(vec![0, 0, 0]).more(copy::CH_MORE()).size(Size::Small)
                        .on_use(move |i: &u32| cx.emit(ChatHeaderEvent::Tool(*i)))
                )
        })
    })
}
