//! 1671 AppDrawer: every app on the car in a drawer: a search that filters them, and the apps in order. (compose eaaaed5c)

use ely_nsh_base::{DrawerVariant, ListVariant, StackVariant, drawer, list, search_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AppDrawer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AppDrawerProps {
    /// Shown while true.
    #[prop(default)]
    pub open: Prop<bool>,
    /// The apps.
    #[prop(default)]
    pub apps: Prop<Vec<SharedString>>,
    /// From the left, right or bottom.
    #[prop(default)]
    pub variant: Prop<AppDrawerVariant>,
}

/// The looks of [`AppDrawer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AppDrawerVariant {
    /// From the left.
    #[default]
    Left,
    /// From the right.
    Right,
    /// From the bottom.
    Bottom,
}

/// What a [`AppDrawer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AppDrawerEvent {
    /// An app was pressed, by index in the full list.
    #[args(app)]
    Launch(u32),
    /// The drawer was closed.
    Close,
}

/// every app on the car in a drawer: a search that filters them, and the apps in order.
#[component]
pub fn AppDrawer(props: AppDrawerProps, cx: Scope<AppDrawerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let query = signal(SharedString::default());
            let shown = move || props.apps.with(|a| a.iter().enumerate().filter(|(_, x)| x.to_lowercase().contains(&query.get().to_lowercase())).map(|(i, _)| i).collect::<Vec<_>>());
            drawer().open(props.open).title(copy::AD_TITLE()).close(copy::AD_CLOSE()).grabber(copy::AD_GRAB())
                .variant(Prop::bind(move || match props.variant.get() { AppDrawerVariant::Left => DrawerVariant::Left, AppDrawerVariant::Right => DrawerVariant::Right, AppDrawerVariant::Bottom => DrawerVariant::Bottom }))
                .on_close(move || cx.emit(AppDrawerEvent::Close))
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            search_field().label(copy::AD_SEARCH()).value(Prop::bind(move || query.get())).placeholder(copy::AD_PLACEHOLDER()).clear(copy::AD_CLEAR()).on_change(move |q: &String| query.set(q.clone().into()))
                        )
                        .child(
                            list().label(copy::AD_TITLE()).empty(copy::AD_EMPTY()).variant(ListVariant::Index)
                                .items(Prop::bind(move || shown().into_iter().map(|i| props.apps.with(|a| a[i].clone())).collect::<Vec<_>>()))
                                .on_select(move |i: &u32| { let all = shown(); cx.emit(AppDrawerEvent::Launch(all[*i as usize] as u32)) })
                        )
                )
        })
    })
}
