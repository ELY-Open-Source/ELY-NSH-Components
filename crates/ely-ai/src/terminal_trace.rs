//! 2557 TerminalTrace: the commands an agent ran: the console with each command and its output, live while the session runs, and the last exit code and time. (compose 56501100)

use ely_nsh_base::{KpiStripVariant, StackVariant, TerminalViewVariant, kpi_strip, stack, terminal_view};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TerminalTrace`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TerminalTraceProps {
    /// The console lines.
    #[prop(default)]
    pub lines: Prop<Vec<SharedString>>,
    /// The session is live.
    #[prop(default)]
    pub running: Prop<bool>,
    /// The last exit code.
    #[prop(default)]
    pub exit: Prop<SharedString>,
    /// How long the last command took.
    #[prop(default)]
    pub duration: Prop<SharedString>,
    /// A panel or bare.
    #[prop(default)]
    pub variant: Prop<TerminalTraceVariant>,
}

/// The looks of [`TerminalTrace`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TerminalTraceVariant {
    /// A panel.
    #[default]
    Panel,
    /// Bare.
    Bare,
}

/// What a [`TerminalTrace`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TerminalTraceEvent {
    /// A command was typed.
    #[args(command)]
    Command(String),
}

/// the commands an agent ran: the console with each command and its output, live while the session runs, and the last exit code and time.
#[component]
pub fn TerminalTrace(props: TerminalTraceProps, cx: Scope<TerminalTraceEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    terminal_view().label(copy::TT_TITLE()).prompt(copy::TT_PROMPT()).lines(props.lines).connected(props.running).labels(split(copy::TT_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { TerminalTraceVariant::Panel => TerminalViewVariant::Panel, TerminalTraceVariant::Bare => TerminalViewVariant::Bare }))
                        .on_command(move |c: &String| cx.emit(TerminalTraceEvent::Command(c.clone())))
                )
                .child(
                    kpi_strip().label(copy::TT_LAST()).items(split(copy::TT_TERMS())).values(Prop::bind(move || vec![props.exit.get(), props.duration.get()])).variant(KpiStripVariant::Ink)
                )
        })
    })
}
