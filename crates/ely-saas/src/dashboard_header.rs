//! 1064 DashboardHeader: the top of a dashboard: the trail to it, its title, when its data last refreshed, and a share key with more actions behind a chevron. (compose 3f0af7ff)

use ely_nsh_base::{BreadcrumbVariant, HeadingVariant, Size, SplitButtonVariant, StackVariant, TextVariant, breadcrumb, heading, split_button, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DashboardHeader`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DashboardHeaderProps {
    /// The dashboard's name.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The levels above it, root first.
    #[prop(default)]
    pub path: Prop<Vec<SharedString>>,
    /// When its data last refreshed.
    #[prop(default)]
    pub updated: Prop<SharedString>,
    /// Slashes or arrows in the trail.
    #[prop(default)]
    pub variant: Prop<DashboardHeaderVariant>,
}

/// The looks of [`DashboardHeader`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DashboardHeaderVariant {
    /// Slashes.
    #[default]
    Slash,
    /// Arrows.
    Arrow,
}

/// What a [`DashboardHeader`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DashboardHeaderEvent {
    /// A level above was pressed.
    #[args(level)]
    Navigate(u32),
    /// Sharing was asked for.
    Share,
    /// Another action was chosen: duplicate, export, delete.
    #[args(action)]
    Action(u32),
}

/// the top of a dashboard: the trail to it, its title, when its data last refreshed, and a share key with more actions behind a chevron.
#[component]
pub fn DashboardHeader(props: DashboardHeaderProps, cx: Scope<DashboardHeaderEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    breadcrumb().items(Prop::bind(move || { let mut p = props.path.get(); p.push(props.title.get()); p })).label(copy::DH_PATH()).expand(copy::DH_EXPAND())
                        .variant(Prop::bind(move || match props.variant.get() { DashboardHeaderVariant::Slash => BreadcrumbVariant::Slash, DashboardHeaderVariant::Arrow => BreadcrumbVariant::Arrow }))
                        .on_navigate(move |i: &u32| cx.emit(DashboardHeaderEvent::Navigate(*i)))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(props.title).variant(HeadingVariant::Title)
                        )
                        .child(
                            split_button().label(copy::DH_SHARE()).items(split(copy::DH_ACTIONS())).more(copy::DH_MORE()).variant(SplitButtonVariant::Outline).size(Size::Small)
                                .on_press(move || cx.emit(DashboardHeaderEvent::Share)).on_select(move |i: &u32| cx.emit(DashboardHeaderEvent::Action(*i)))
                        )
                )
                .child(
                    text().text(Prop::bind(move || SharedString::from(copy::DH_UPDATED().replace("{time}", &props.updated.get())))).variant(TextVariant::Muted)
                )
        })
    })
}
