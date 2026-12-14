//! 1241 ContainerLogs: a pod's container logs: a pick of container, a key to copy what shows, and that container's lines with level filters and follow. (compose 849b3d11)

use ely_nsh_base::{CopyButtonVariant, LogViewerVariant, SelectItem, SelectVariant, Size, StackVariant, copy_button, log_viewer, select, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ContainerLogs`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ContainerLogsProps {
    /// The pod's containers.
    #[prop(default)]
    pub containers: Prop<Vec<SharedString>>,
    /// Each line's container.
    #[prop(default)]
    pub owners: Prop<Vec<u32>>,
    /// The lines, oldest first, each LEVEL: message.
    #[prop(default)]
    pub lines: Prop<Vec<SharedString>>,
    /// Console or bare.
    #[prop(default)]
    pub variant: Prop<ContainerLogsVariant>,
}

/// The looks of [`ContainerLogs`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ContainerLogsVariant {
    /// A console.
    #[default]
    Console,
    /// Bare.
    Bare,
}

/// What a [`ContainerLogs`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ContainerLogsEvent {
    /// Another container was picked.
    #[args(container)]
    Container(u32),
}

/// a pod's container logs: a pick of container, a key to copy what shows, and that container's lines with level filters and follow.
#[component]
pub fn ContainerLogs(props: ContainerLogsProps, cx: Scope<ContainerLogsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let shown = move || props.owners.with(|o| props.lines.with(|l| (0..l.len()).filter(|i| o.get(*i).copied().unwrap_or(0) == at.get()).map(|i| l[i].clone()).collect::<Vec<_>>()));
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            select().label(copy::CT_CONTAINER()).placeholder(copy::CT_PICK()).clear("").size(Size::Small).variant(SelectVariant::Quiet)
                                .items(Prop::bind(move || props.containers.with(|c| c.iter().enumerate().map(|(i, n)| SelectItem::new(i.to_string(), n.clone())).collect::<Vec<_>>())))
                                .value(Prop::bind(move || Some(SharedString::from(at.get().to_string()))))
                                .on_change(move |v: &String| { if let Ok(i) = v.parse::<u32>() { at.set(i); cx.emit(ContainerLogsEvent::Container(i)) } })
                        )
                        .child(
                            copy_button().label(copy::CT_COPY()).value(Prop::bind(move || SharedString::from(shown().join("\n")))).variant(CopyButtonVariant::Quiet).size(Size::Small)
                        )
                )
                .child(
                    log_viewer().label(copy::CT_LABEL()).placeholder(copy::CT_FILTER_HINT()).levels(split(copy::CT_LEVELS())).follow(copy::CT_FOLLOW()).paused(copy::CT_PAUSED()).lines(Prop::bind(shown))
                        .variant(Prop::bind(move || match props.variant.get() { ContainerLogsVariant::Console => LogViewerVariant::Console, ContainerLogsVariant::Bare => LogViewerVariant::Bare }))
                )
        })
    })
}
