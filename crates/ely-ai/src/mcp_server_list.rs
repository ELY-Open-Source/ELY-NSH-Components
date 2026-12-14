//! 2567 McpServerList: the MCP servers connected: each server with its address, a dot for connected, connecting or failed, and a switch to turn it on, with a key to add a server. (compose 56501100)

use ely_nsh_base::{ButtonVariant, PanelVariant, Size, StackVariant, StatusDotVariant, SwitchVariant, button, panel, stack, status_dot, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`McpServerList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct McpServerListProps {
    /// Each server.
    #[prop(default)]
    pub servers: Prop<Vec<SharedString>>,
    /// Each server's address.
    #[prop(default)]
    pub urls: Prop<Vec<SharedString>>,
    /// 0 connected, 1 connecting, 2 failed.
    #[prop(default)]
    pub states: Prop<Vec<u32>>,
    /// The servers turned on.
    #[prop(default)]
    pub enabled: Prop<Vec<u32>>,
    /// A fill or a dot.
    #[prop(default)]
    pub variant: Prop<McpServerListVariant>,
}

/// The looks of [`McpServerList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum McpServerListVariant {
    /// A fill.
    #[default]
    Fill,
    /// A dot.
    Dot,
}

/// What a [`McpServerList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum McpServerListEvent {
    /// A server was turned on or off.
    #[args(server, on)]
    Toggle(u32, bool),
    /// Add was pressed.
    Add,
}

/// the MCP servers connected: each server with its address, a dot for connected, connecting or failed, and a switch to turn it on, with a key to add a server.
#[component]
pub fn McpServerList(props: McpServerListProps, cx: Scope<McpServerListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let rows = dynamic(move || stack().variant(StackVariant::Column).children(props.servers.get().into_iter().enumerate().map(move |(i, s)| { let st = props.states.with(|v| v.get(i).copied().unwrap_or(2));
              stack().variant(StackVariant::Row)
                .child(status_dot().size(Size::Small).label(split(copy::MC_STATES()).get(st as usize).cloned().unwrap_or_default())
                  .variant(match st { 0 => StatusDotVariant::Online, 1 => StatusDotVariant::Busy, _ => StatusDotVariant::Offline }))
                .child(switch().label(s).hint(props.urls.with(|u| u.get(i).cloned().unwrap_or_default())).on(copy::MC_ON()).off(copy::MC_OFF()).size(Size::Small)
                  .checked(props.enabled.with(|e| e.contains(&(i as u32))))
                  .variant(match props.variant.get() { McpServerListVariant::Fill => SwitchVariant::Fill, McpServerListVariant::Dot => SwitchVariant::Dot })
                  .on_change(move |on: &bool| cx.emit(McpServerListEvent::Toggle(i as u32, *on)))).into_element() }).collect::<Vec<_>>()));
            panel().title(copy::MC_TITLE()).meta(Prop::bind(move || SharedString::from(props.enabled.with(|e| e.len()).to_string()))).variant(PanelVariant::Ruled)
                .child(
                    rows
                )
                .child(
                    button().label(copy::MC_ADD()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(McpServerListEvent::Add))
                )
        })
    })
}
