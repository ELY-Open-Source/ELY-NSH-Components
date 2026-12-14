//! 1182 BuildStatusBadge: a build's state in a line: a lamp with the state word, the workflow and run number as a stamp, and a link to the run. (compose 849b3d11)

use ely_nsh_base::{BadgeVariant, LinkVariant, Size, StackVariant, StatusDotVariant, badge, link, stack, status_dot};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BuildStatusBadge`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BuildStatusBadgeProps {
    /// The workflow's name.
    #[prop(default)]
    pub workflow: Prop<SharedString>,
    /// The run number.
    #[prop(default)]
    pub run: Prop<u32>,
    /// 0 passing, 1 running, 2 failing, 3 canceled.
    #[prop(default)]
    pub state: Prop<u32>,
    /// An outline or ink stamp.
    #[prop(default)]
    pub variant: Prop<BuildStatusBadgeVariant>,
}

/// The looks of [`BuildStatusBadge`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BuildStatusBadgeVariant {
    /// An outline stamp.
    #[default]
    Outline,
    /// An ink stamp.
    Ink,
}

/// What a [`BuildStatusBadge`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BuildStatusBadgeEvent {
    /// The run was opened.
    Open,
}

/// a build's state in a line: a lamp with the state word, the workflow and run number as a stamp, and a link to the run.
#[component]
pub fn BuildStatusBadge(props: BuildStatusBadgeProps, cx: Scope<BuildStatusBadgeEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let word = move || SharedString::from(ely_nsh_base::copy::parts(copy::BB_STATES()).into_iter().nth(props.state.get().min(3) as usize).unwrap_or_default());
            stack().variant(StackVariant::Row)
                .child(
                    status_dot().label(Prop::bind(word)).size(Size::Small)
                        .variant(Prop::bind(move || match props.state.get() { 0 => StatusDotVariant::Online, 1 => StatusDotVariant::Idle, 2 => StatusDotVariant::Busy, _ => StatusDotVariant::Offline }))
                )
                .child(
                    badge().size(Size::Small).label(Prop::bind(move || SharedString::from(copy::BB_RUN().replace("{name}", &props.workflow.get()).replace("{n}", &props.run.get().to_string()))))
                        .variant(Prop::bind(move || match props.variant.get() { BuildStatusBadgeVariant::Outline => BadgeVariant::Outline, BuildStatusBadgeVariant::Ink => BadgeVariant::Ink }))
                )
                .child(
                    link().text(copy::BB_OPEN()).href("").variant(LinkVariant::Inline).on_press(move || cx.emit(BuildStatusBadgeEvent::Open))
                )
        })
    })
}
