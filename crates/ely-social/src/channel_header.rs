//! 1904 ChannelHeader: the top of a channel: its hash name, the topic folded to one line beside a rule, the member count, and threads, pins, members and search keys. (compose 514165b9)

use ely_nsh_base::{CaptionVariant, DividerVariant, HeadingVariant, IconGlyph, Size, StackVariant, ToolbarVariant, caption, divider, heading, stack, toolbar, truncate};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ChannelHeader`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ChannelHeaderProps {
    /// The channel's name.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// What it is for.
    #[prop(default)]
    pub topic: Prop<SharedString>,
    /// How many can see it.
    #[prop(default)]
    pub members: Prop<u32>,
    /// A bar or keys.
    #[prop(default)]
    pub variant: Prop<ChannelHeaderVariant>,
}

/// The looks of [`ChannelHeader`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ChannelHeaderVariant {
    /// A bar.
    #[default]
    Bar,
    /// Keys.
    Keys,
}

/// What a [`ChannelHeader`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ChannelHeaderEvent {
    /// A key was pressed: 0 threads, 1 pins, 2 members, 3 search.
    #[args(tool)]
    Tool(u32),
}

/// the top of a channel: its hash name, the topic folded to one line beside a rule, the member count, and threads, pins, members and search keys.
#[component]
pub fn ChannelHeader(props: ChannelHeaderProps, cx: Scope<ChannelHeaderEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Row)
                .child(
                    heading().text(Prop::bind(move || SharedString::from(format!("# {}", props.name.get())))).variant(HeadingVariant::Section)
                )
                .child(
                    divider().variant(DividerVariant::Vertical)
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            truncate().text(props.topic).lines(1u32).more(copy::CR_MORE()).less(copy::CR_LESS())
                        )
                        .child(
                            caption().text(Prop::bind(move || SharedString::from(copy::CR_MEMBERS().replace("{n}", &props.members.get().to_string())))).variant(CaptionVariant::Note)
                        )
                )
                .child(
                    toolbar().label(copy::CR_TOOLS_LABEL()).tools(split(copy::CR_TOOLS())).glyphs(vec![IconGlyph::Chat, IconGlyph::Pin, IconGlyph::Grid, IconGlyph::Search]).groups(split(copy::CR_GROUPS())).members(vec![0, 0, 1, 1]).more(copy::CR_MORE_TOOLS()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { ChannelHeaderVariant::Bar => ToolbarVariant::Bar, ChannelHeaderVariant::Keys => ToolbarVariant::Keys }))
                        .on_use(move |i: &u32| cx.emit(ChannelHeaderEvent::Tool(*i)))
                )
        })
    })
}
