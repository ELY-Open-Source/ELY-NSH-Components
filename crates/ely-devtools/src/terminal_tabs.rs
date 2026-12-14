//! 1266 TerminalTabs: several terminals in tabs: a tab per terminal with a key for a new one, and the shown terminal's console. (compose 849b3d11)

use ely_nsh_base::{IconButtonVariant, IconGlyph, SegmentedNavVariant, Size, StackVariant, TerminalViewVariant, icon_button, segmented_nav, stack, terminal_view};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TerminalTabs`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TerminalTabsProps {
    /// The terminals.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each terminal's output so far.
    #[prop(default)]
    pub outputs: Prop<Vec<Vec<SharedString>>>,
    /// Printed before each command.
    #[prop(default)]
    pub prompt: Prop<SharedString>,
    /// Panel or bare console.
    #[prop(default)]
    pub variant: Prop<TerminalTabsVariant>,
}

/// The looks of [`TerminalTabs`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TerminalTabsVariant {
    /// A panel.
    #[default]
    Panel,
    /// Bare.
    Bare,
}

/// What a [`TerminalTabs`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TerminalTabsEvent {
    /// A command was entered in a terminal.
    #[args(terminal, command)]
    Command(u32, String),
    /// A new terminal was asked for.
    New,
    /// Another terminal was shown.
    #[args(terminal)]
    Switch(u32),
}

/// several terminals in tabs: a tab per terminal with a key for a new one, and the shown terminal's console.
#[component]
pub fn TerminalTabs(props: TerminalTabsProps, cx: Scope<TerminalTabsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let console = dynamic(move || { let k = at.get(); terminal_view().label(copy::TT_CONSOLE()).prompt(props.prompt.get()).labels(split(copy::TT_WORDS())).connected(true).size(Size::Small)
                .lines(props.outputs.with(|o| o.get(k as usize).cloned().unwrap_or_default()))
                .variant(match props.variant.get() { TerminalTabsVariant::Panel => TerminalViewVariant::Panel, TerminalTabsVariant::Bare => TerminalViewVariant::Bare })
                .on_command(move |c: &String| cx.emit(TerminalTabsEvent::Command(k, c.clone()))).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            segmented_nav().label(copy::TT_LABEL()).items(props.names).current(Prop::bind(move || at.get())).variant(SegmentedNavVariant::Open).size(Size::Small)
                                .on_change(move |i: &u32| { at.set(*i); cx.emit(TerminalTabsEvent::Switch(*i)) })
                        )
                        .child(
                            icon_button().glyph(IconGlyph::Plus).label(copy::TT_NEW()).variant(IconButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(TerminalTabsEvent::New))
                        )
                )
                .child(
                    console
                )
        })
    })
}
