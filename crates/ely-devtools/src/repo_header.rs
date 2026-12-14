//! 1159 RepoHeader: the head of a repository page: its name, whether it is public, the description, the counts of stars, forks, issues and pull requests, and keys to star, fork and copy the clone URL. (compose 849b3d11)

use ely_nsh_base::{ButtonVariant, CopyButtonVariant, PanelVariant, Size, StackVariant, button, copy_button, kpi_strip, panel, stack, text, toggle_button};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RepoHeader`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RepoHeaderProps {
    /// The repository, as owner/name.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// What it is.
    #[prop(default)]
    pub description: Prop<SharedString>,
    /// 0 public, 1 private.
    #[prop(default)]
    pub visibility: Prop<u32>,
    /// Stars, forks, open issues, open pull requests.
    #[prop(default)]
    pub counts: Prop<Vec<u32>>,
    /// The clone URL.
    #[prop(default)]
    pub clone: Prop<SharedString>,
    /// The viewer has starred it.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// Ruled or ink.
    #[prop(default)]
    pub variant: Prop<RepoHeaderVariant>,
}

/// The looks of [`RepoHeader`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RepoHeaderVariant {
    /// A ruled panel.
    #[default]
    Ruled,
    /// An ink panel.
    Ink,
}

/// What a [`RepoHeader`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RepoHeaderEvent {
    /// The star key was toggled.
    #[args(starred)]
    Star(bool),
    /// A fork was asked for.
    Fork,
}

/// the head of a repository page: its name, whether it is public, the description, the counts of stars, forks, issues and pull requests, and keys to star, fork and copy the clone URL.
#[component]
pub fn RepoHeader(props: RepoHeaderProps, cx: Scope<RepoHeaderEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(props.name).meta(Prop::bind(move || SharedString::from(ely_nsh_base::copy::parts(copy::RH_VISIBILITY()).into_iter().nth(props.visibility.get().min(1) as usize).unwrap_or_default())))
                .variant(Prop::bind(move || match props.variant.get() { RepoHeaderVariant::Ruled => PanelVariant::Ruled, RepoHeaderVariant::Ink => PanelVariant::Ink }))
                .child(
                    text().text(props.description)
                )
                .child(
                    kpi_strip().label(copy::RH_STATS_LABEL()).items(split(copy::RH_STATS())).values(Prop::bind(move || props.counts.with(|c| c.iter().map(|n| SharedString::from(n.to_string())).collect::<Vec<_>>())))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            toggle_button().label(copy::RH_STAR()).pressed(props.checked).size(Size::Small).on_change(move |v: &bool| cx.emit(RepoHeaderEvent::Star(*v)))
                        )
                        .child(
                            button().label(copy::RH_FORK()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(RepoHeaderEvent::Fork))
                        )
                        .child(
                            copy_button().value(props.clone).label(copy::RH_CLONE()).variant(CopyButtonVariant::Outline).size(Size::Small)
                        )
                )
        })
    })
}
