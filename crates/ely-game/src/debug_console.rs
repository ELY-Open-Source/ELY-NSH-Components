//! 2178 DebugConsole: the in-game console: the log so far, a prompt to type commands such as spawn and teleport, and the commands it knows. (compose d6285785)

use ely_nsh_base::{Size, StackVariant, TerminalViewVariant, kbd, stack, terminal_view};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DebugConsole`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DebugConsoleProps {
    /// The output so far.
    #[prop(default)]
    pub lines: Prop<Vec<SharedString>>,
    /// The commands it knows.
    #[prop(default)]
    pub commands: Prop<Vec<SharedString>>,
    /// Whether the game is attached.
    #[prop(default)]
    pub connected: Prop<bool>,
    /// A panel or bare.
    #[prop(default)]
    pub variant: Prop<DebugConsoleVariant>,
    /// The console's height.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`DebugConsole`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DebugConsoleVariant {
    /// A panel.
    #[default]
    Panel,
    /// Bare.
    Bare,
}

/// What a [`DebugConsole`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DebugConsoleEvent {
    /// A command was run.
    #[args(command)]
    Run(String),
    /// The console was cleared.
    Clear,
}

/// the in-game console: the log so far, a prompt to type commands such as spawn and teleport, and the commands it knows.
#[component]
pub fn DebugConsole(props: DebugConsoleProps, cx: Scope<DebugConsoleEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    terminal_view().label(copy::DC_TITLE()).prompt(copy::DC_PROMPT()).lines(props.lines).connected(props.connected).labels(split(copy::DC_WORDS())).size(props.size)
                        .variant(Prop::bind(move || match props.variant.get() { DebugConsoleVariant::Panel => TerminalViewVariant::Panel, DebugConsoleVariant::Bare => TerminalViewVariant::Bare }))
                        .on_command(move |v: &String| cx.emit(DebugConsoleEvent::Run(v.clone()))).on_clear(move || cx.emit(DebugConsoleEvent::Clear))
                )
                .child(
                    kbd().keys(props.commands).action(copy::DC_KNOWN()).size(Size::Small)
                )
        })
    })
}
