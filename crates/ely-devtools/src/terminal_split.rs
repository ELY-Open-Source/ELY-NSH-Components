//! 1267 TerminalSplit: two terminals side by side or stacked: a switch between the two layouts, and each terminal under its title. (compose 849b3d11)

use ely_nsh_base::{HeadingVariant, Size, StackVariant, TerminalViewVariant, heading, segmented_control, stack, terminal_view};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TerminalSplit`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TerminalSplitProps {
    /// The two terminals' titles.
    #[prop(default)]
    pub titles: Prop<Vec<SharedString>>,
    /// The first terminal's output.
    #[prop(default)]
    pub first: Prop<Vec<SharedString>>,
    /// The second terminal's output.
    #[prop(default)]
    pub second: Prop<Vec<SharedString>>,
    /// Printed before each command.
    #[prop(default)]
    pub prompt: Prop<SharedString>,
    /// Panel or bare consoles.
    #[prop(default)]
    pub variant: Prop<TerminalSplitVariant>,
}

/// The looks of [`TerminalSplit`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TerminalSplitVariant {
    /// Panels.
    #[default]
    Panel,
    /// Bare.
    Bare,
}

/// What a [`TerminalSplit`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TerminalSplitEvent {
    /// A command was entered: 0 the first terminal, 1 the second.
    #[args(terminal, command)]
    Command(u32, String),
}

/// two terminals side by side or stacked: a switch between the two layouts, and each terminal under its title.
#[component]
pub fn TerminalSplit(props: TerminalSplitProps, cx: Scope<TerminalSplitEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let layout = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let look = move || match props.variant.get() { TerminalSplitVariant::Panel => TerminalViewVariant::Panel, TerminalSplitVariant::Bare => TerminalViewVariant::Bare };
            let pane = move |k: u32| stack().variant(StackVariant::Column)
                .child(heading().text(props.titles.with(|t| t.get(k as usize).cloned().unwrap_or_default())).variant(HeadingVariant::Section))
                .child(terminal_view().label(copy::TX_CONSOLE()).prompt(props.prompt.get()).labels(split(copy::TX_WORDS())).connected(true).size(Size::Small).variant(look())
                    .lines(if k == 0 { props.first.get() } else { props.second.get() })
                    .on_command(move |c: &String| cx.emit(TerminalSplitEvent::Command(k, c.clone()))));
            let panes = dynamic(move || stack().variant(if layout.get() == 0 { StackVariant::Row } else { StackVariant::Column }).child(pane(0)).child(pane(1)).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::TX_LAYOUT()).items(split(copy::TX_LAYOUTS())).value(Prop::bind(move || layout.get())).size(Size::Small).on_change(move |i: &u32| layout.set(*i))
                )
                .child(
                    panes
                )
        })
    })
}
