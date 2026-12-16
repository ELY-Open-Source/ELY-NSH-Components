//! 1121 SettingsLayout: the frame around every settings page: a sidebar of pages grouped by area, the open page's title and area over its pane, and a filter that narrows the pages. (compose ffc44666)

use ely_nsh_base::{PanelVariant, SideBarVariant, Size, StackVariant, TextVariant, panel, search_field, side_bar, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SettingsLayout`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SettingsLayoutProps {
    /// The areas.
    #[prop(default)]
    pub sections: Prop<Vec<SharedString>>,
    /// The pages.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// The area each page sits in.
    #[prop(default)]
    pub members: Prop<Vec<u32>>,
    /// What each page holds.
    #[prop(default)]
    pub hints: Prop<Vec<SharedString>>,
    /// A line at the foot of the sidebar.
    #[prop(default)]
    pub footer: Prop<SharedString>,
    /// A panel or ink sidebar.
    #[prop(default)]
    pub variant: Prop<SettingsLayoutVariant>,
}

/// The looks of [`SettingsLayout`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SettingsLayoutVariant {
    /// A panel sidebar.
    #[default]
    Panel,
    /// An ink sidebar.
    Ink,
}

/// What a [`SettingsLayout`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SettingsLayoutEvent {
    /// A page was opened.
    #[args(page)]
    Navigate(u32),
}

/// the frame around every settings page: a sidebar of pages grouped by area, the open page's title and area over its pane, and a filter that narrows the pages.
#[component]
pub fn SettingsLayout(props: SettingsLayoutProps, cx: Scope<SettingsLayoutEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let current = signal(0u32);
            let query = signal(String::new());
            let keep = move || props.items.with(|it| it.iter().enumerate().filter(|(_, x)| x.to_lowercase().contains(&query.get().to_lowercase())).map(|(i, _)| i).collect::<Vec<_>>());
            stack().variant(StackVariant::Row)
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            search_field().label(copy::ST_FIND()).placeholder(copy::ST_FIND_HINT()).clear(copy::ST_CLEAR()).size(Size::Small).on_change(move |v: &String| query.set(v.clone()))
                        )
                        .child(
                            side_bar().label(copy::ST_LABEL()).sections(props.sections).footer(props.footer).toggle(Prop::bind(move || ely_nsh_base::copy::parts(copy::ST_TOGGLE()).into_iter().map(SharedString::from).collect::<Vec<_>>()))
                                .items(Prop::bind(move || props.items.with(|it| keep().into_iter().map(|i| it[i].clone()).collect::<Vec<_>>())))
                                .members(Prop::bind(move || props.members.with(|m| keep().into_iter().map(|i| m.get(i).copied().unwrap_or(0)).collect::<Vec<_>>())))
                                .current(Prop::bind(move || keep().iter().position(|i| *i as u32 == current.get()).unwrap_or(u32::MAX as usize) as u32))
                                .variant(Prop::bind(move || match props.variant.get() { SettingsLayoutVariant::Panel => SideBarVariant::Panel, SettingsLayoutVariant::Ink => SideBarVariant::Ink }))
                                .on_navigate(move |i: &u32| { if let Some(at) = keep().get(*i as usize) { current.set(*at as u32); cx.emit(SettingsLayoutEvent::Navigate(*at as u32)) } })
                        )
                )
                .child(
                    panel().variant(PanelVariant::Ruled)
                        .title(Prop::bind(move || props.items.with(|it| it.get(current.get() as usize).cloned().unwrap_or_default())))
                        .meta(Prop::bind(move || props.sections.with(|s| s.get(props.members.with(|m| m.get(current.get() as usize).copied().unwrap_or(0)) as usize).cloned().unwrap_or_default())))
                        .child(
                            text().variant(TextVariant::Muted).text(Prop::bind(move || props.hints.with(|h| h.get(current.get() as usize).cloned().unwrap_or_default())))
                        )
                )
        })
    })
}
