//! 1231 ConnectionManager: saved database connections: each with its lamp, host and a connect key, then fields for a new one with a key that tests and saves it. (compose 82517136)

use ely_nsh_base::{ButtonVariant, DividerVariant, LoadingButtonVariant, PanelVariant, Size, StackVariant, StatusDotVariant, TextVariant, button, divider, loading_button, panel, stack, status_dot, text, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ConnectionManager`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ConnectionManagerProps {
    /// The saved connections.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each one's host and port.
    #[prop(default)]
    pub hosts: Prop<Vec<SharedString>>,
    /// Each one: 0 connected, 1 idle, 2 failing.
    #[prop(default)]
    pub states: Prop<Vec<u32>>,
    /// A new connection is being tested.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// Ruled or inset.
    #[prop(default)]
    pub variant: Prop<ConnectionManagerVariant>,
}

/// The looks of [`ConnectionManager`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ConnectionManagerVariant {
    /// A ruled panel.
    #[default]
    Ruled,
    /// An inset panel.
    Inset,
}

/// What a [`ConnectionManager`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ConnectionManagerEvent {
    /// A saved connection was opened.
    #[args(connection)]
    Connect(u32),
    /// A new connection was tested and saved.
    #[args(name, host, user)]
    Add(String, String, String),
}

/// saved database connections: each with its lamp, host and a connect key, then fields for a new one with a key that tests and saves it.
#[component]
pub fn ConnectionManager(props: ConnectionManagerProps, cx: Scope<ConnectionManagerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let name = signal(String::new());
            let host = signal(String::new());
            let user = signal(String::new());
            let rows = dynamic(move || stack().variant(StackVariant::Column).children(props.names.get().into_iter().enumerate().map(move |(i, n)| { let s = props.states.with(|x| x.get(i).copied().unwrap_or(1).min(2));
                stack().variant(StackVariant::Row)
                    .child(status_dot().label(SharedString::from(ely_nsh_base::copy::parts(copy::CN_STATES()).into_iter().nth(s as usize).unwrap_or_default())).size(Size::Small)
                        .variant(match s { 0 => StatusDotVariant::Online, 1 => StatusDotVariant::Idle, _ => StatusDotVariant::Busy }))
                    .child(text().text(n))
                    .child(text().variant(TextVariant::Muted).text(props.hosts.with(|h| h.get(i).cloned().unwrap_or_default())))
                    .child(button().label(copy::CN_CONNECT()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(ConnectionManagerEvent::Connect(i as u32)))) })).into_element());
            panel().title(copy::CN_TITLE()).meta(Prop::bind(move || SharedString::from(copy::CN_COUNT().replace("{n}", &props.names.with(|n| n.len()).to_string()))))
                .variant(Prop::bind(move || match props.variant.get() { ConnectionManagerVariant::Ruled => PanelVariant::Ruled, ConnectionManagerVariant::Inset => PanelVariant::Inset }))
                .child(
                    rows
                )
                .child(
                    divider().label(copy::CN_NEW()).variant(DividerVariant::Rule)
                )
                .child(
                    text_field().label(copy::CN_NAME()).placeholder(copy::CN_NAME_HINT()).size(Size::Small).on_change(move |v: &String| name.set(v.clone()))
                )
                .child(
                    text_field().label(copy::CN_HOST()).placeholder(copy::CN_HOST_HINT()).size(Size::Small).on_change(move |v: &String| host.set(v.clone()))
                )
                .child(
                    text_field().label(copy::CN_USER()).placeholder(copy::CN_USER_HINT()).size(Size::Small).on_change(move |v: &String| user.set(v.clone()))
                )
                .child(
                    loading_button().label(copy::CN_TEST()).loading(props.loading).variant(LoadingButtonVariant::Primary).size(Size::Small)
                        .on_press(move || cx.emit(ConnectionManagerEvent::Add(name.get(), host.get(), user.get())))
                )
        })
    })
}
