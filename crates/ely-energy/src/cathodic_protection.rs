//! 2409 CathodicProtection: cathodic protection: on and off potentials at each test post along the line, and the posts that miss the protection criterion, to open. (compose df1b3680)

use ely_nsh_base::{DataTableVariant, LineChartVariant, Size, StackVariant, data_table, line_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CathodicProtection`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CathodicProtectionProps {
    /// The test posts, upstream first.
    #[prop(default)]
    pub posts: Prop<Vec<SharedString>>,
    /// Each post's on potential, in mV.
    #[prop(default)]
    pub energized: Prop<Vec<f64>>,
    /// Each post's instant-off potential, in mV.
    #[prop(default)]
    pub instant: Prop<Vec<f64>>,
    /// Lines or areas.
    #[prop(default)]
    pub variant: Prop<CathodicProtectionVariant>,
}

/// The looks of [`CathodicProtection`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CathodicProtectionVariant {
    /// Lines.
    #[default]
    Line,
    /// Areas.
    Area,
}

/// What a [`CathodicProtection`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CathodicProtectionEvent {
    /// A failing post was opened.
    #[args(post)]
    Open(u32),
}

/// cathodic protection: on and off potentials at each test post along the line, and the posts that miss the protection criterion, to open.
#[component]
pub fn CathodicProtection(props: CathodicProtectionProps, cx: Scope<CathodicProtectionEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let failing = move || props.instant.with(|o| o.iter().enumerate().filter(|(_, v)| **v > -850.0).map(|(i, v)| (i, *v)).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    line_chart().label(copy::CX_TITLE()).series(split(copy::CX_SERIES())).values(Prop::bind(move || vec![props.energized.get(), props.instant.get()])).ticks(props.posts).unit(copy::CX_MV())
                        .variant(Prop::bind(move || match props.variant.get() { CathodicProtectionVariant::Line => LineChartVariant::Line, CathodicProtectionVariant::Area => LineChartVariant::Area }))
                )
                .child(
                    data_table().label(copy::CX_FAILING()).columns(split(copy::CX_COLUMNS())).empty(copy::CX_EMPTY()).sort(copy::CX_SORT()).variant(DataTableVariant::Outline).size(Size::Small)
                        .rows(Prop::bind(move || failing().into_iter().map(|(i, v)| vec![props.posts.with(|p| p.get(i).cloned().unwrap_or_default()), SharedString::from(format!("{v:.0}"))]).collect::<Vec<_>>()))
                        .on_select(move |i: &u32| if let Some((n, _)) = failing().get(*i as usize) { cx.emit(CathodicProtectionEvent::Open(*n as u32)) })
                )
        })
    })
}
