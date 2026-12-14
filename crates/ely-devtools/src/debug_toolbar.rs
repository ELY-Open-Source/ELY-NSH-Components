//! 1262 DebugToolbar: the debugger's keys: a lamp and line for where the program stopped, then continue or pause, step over, step into, step out, restart and stop. (compose 849b3d11)

use ely_nsh_base::{IconGlyph, Size, StackVariant, StatusDotVariant, TextVariant, ToolbarVariant, stack, status_dot, text, toolbar};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DebugToolbar`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DebugToolbarProps {
    /// The program is stopped at a breakpoint.
    #[prop(default)]
    pub halted: Prop<bool>,
    /// Where it stopped, as file:line.
    #[prop(default)]
    pub location: Prop<SharedString>,
    /// A bar or keys.
    #[prop(default)]
    pub variant: Prop<DebugToolbarVariant>,
}

/// The looks of [`DebugToolbar`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DebugToolbarVariant {
    /// A bar.
    #[default]
    Bar,
    /// Keys.
    Keys,
}

/// What a [`DebugToolbar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DebugToolbarEvent {
    /// A key was used: 0 continue or pause, 1 step over, 2 step into, 3 step out, 4 restart, 5 stop.
    #[args(key)]
    Use(u32),
}

/// the debugger's keys: a lamp and line for where the program stopped, then continue or pause, step over, step into, step out, restart and stop.
#[component]
pub fn DebugToolbar(props: DebugToolbarProps, cx: Scope<DebugToolbarEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Row)
                .child(
                    status_dot().label(Prop::bind(move || SharedString::from(ely_nsh_base::copy::parts(copy::DB_STATES()).into_iter().nth(props.halted.get() as usize).unwrap_or_default()))).size(Size::Small)
                        .variant(Prop::bind(move || if props.halted.get() { StatusDotVariant::Idle } else { StatusDotVariant::Online }))
                )
                .child(
                    toolbar().label(copy::DB_LABEL()).groups(split(copy::DB_GROUPS())).members(vec![0, 1, 1, 1, 2, 2]).more(copy::DB_MORE()).size(Size::Small)
                        .tools(Prop::bind(move || { let mut t = split(copy::DB_TOOLS()); if !props.halted.get() { t[0] = SharedString::from(copy::DB_PAUSE()) } t }))
                        .glyphs(Prop::bind(move || vec![if props.halted.get() { IconGlyph::Play } else { IconGlyph::Pause }, IconGlyph::Next, IconGlyph::Enter, IconGlyph::TurnBack, IconGlyph::Restore, IconGlyph::Stop]))
                        .variant(Prop::bind(move || match props.variant.get() { DebugToolbarVariant::Bar => ToolbarVariant::Bar, DebugToolbarVariant::Keys => ToolbarVariant::Keys }))
                        .on_use(move |i: &u32| cx.emit(DebugToolbarEvent::Use(*i)))
                )
                .child(
                    text().variant(TextVariant::Muted).text(Prop::bind(move || if props.halted.get() { SharedString::from(copy::DB_AT().replace("{where}", &props.location.get())) } else { SharedString::from(copy::DB_RUNNING()) }))
                )
        })
    })
}
