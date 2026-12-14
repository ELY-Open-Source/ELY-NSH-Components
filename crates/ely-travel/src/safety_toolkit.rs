//! 1740 SafetyToolkit: help during a ride: an emergency key held to call, a check-in line, and the safety tools in a list. (compose f117ead0)

use ely_nsh_base::{AlertVariant, HoldButtonVariant, ListVariant, PanelVariant, Size, alert, hold_button, list, panel};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SafetyToolkit`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SafetyToolkitProps {
    /// The safety tools.
    #[prop(default)]
    pub tools: Prop<Vec<SharedString>>,
    /// A line under each tool.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// Rows or an index.
    #[prop(default)]
    pub variant: Prop<SafetyToolkitVariant>,
}

/// The looks of [`SafetyToolkit`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SafetyToolkitVariant {
    /// Rows.
    #[default]
    Rows,
    /// An index.
    Index,
}

/// What a [`SafetyToolkit`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SafetyToolkitEvent {
    /// The emergency key was held.
    Emergency,
    /// A tool was picked.
    #[args(tool)]
    Tool(u32),
}

/// help during a ride: an emergency key held to call, a check-in line, and the safety tools in a list.
#[component]
pub fn SafetyToolkit(props: SafetyToolkitProps, cx: Scope<SafetyToolkitEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            panel().title(copy::SK_TITLE()).meta(copy::SK_META()).variant(PanelVariant::Ruled)
                .child(
                    hold_button().label(copy::SK_EMERGENCY()).variant(HoldButtonVariant::Emergency).size(Size::Large).on_confirm(move || cx.emit(SafetyToolkitEvent::Emergency))
                )
                .child(
                    alert().title(copy::SK_CHECK()).body(copy::SK_CHECK_BODY()).variant(AlertVariant::Info)
                )
                .child(
                    list().label(copy::SK_TOOLS()).items(props.tools).descriptions(props.details).empty(copy::SK_EMPTY())
                        .variant(Prop::bind(move || match props.variant.get() { SafetyToolkitVariant::Rows => ListVariant::Rows, SafetyToolkitVariant::Index => ListVariant::Index }))
                        .on_select(move |i: &u32| cx.emit(SafetyToolkitEvent::Tool(*i)))
                )
        })
    })
}
