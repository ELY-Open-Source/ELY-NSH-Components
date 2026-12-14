//! 2320 StringCurrent: string currents in a combiner box: each string's current against what it should carry, and the strings running low. (compose df1b3680)

use ely_nsh_base::{BarChartVariant, ListVariant, StackVariant, bar_chart, list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`StringCurrent`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StringCurrentProps {
    /// Each string.
    #[prop(default)]
    pub strings: Prop<Vec<SharedString>>,
    /// Each string's current.
    #[prop(default)]
    pub current: Prop<Vec<f64>>,
    /// The current each should carry.
    #[prop(default)]
    pub expected: Prop<Vec<f64>>,
    /// Rows or an index.
    #[prop(default)]
    pub variant: Prop<StringCurrentVariant>,
}

/// The looks of [`StringCurrent`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StringCurrentVariant {
    /// Rows.
    #[default]
    Rows,
    /// An index.
    Index,
}

/// What a [`StringCurrent`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StringCurrentEvent {
    /// A low string was opened.
    #[args(string)]
    Open(u32),
}

/// string currents in a combiner box: each string's current against what it should carry, and the strings running low.
#[component]
pub fn StringCurrent(props: StringCurrentProps, cx: Scope<StringCurrentEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let low = move || props.strings.with(|s| s.iter().enumerate().filter(|(i, _)| { let a = props.current.with(|c| c.get(*i).copied().unwrap_or(0.0)); let e = props.expected.with(|x| x.get(*i).copied().unwrap_or(0.0)); a < e * 0.8 }).map(|(i, n)| (i, n.clone())).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    bar_chart().label(copy::ST_TITLE()).series(split(copy::ST_SERIES())).values(Prop::bind(move || vec![props.current.get(), props.expected.get()])).categories(props.strings).unit(copy::ST_AMPS()).variant(BarChartVariant::Grouped)
                )
                .child(
                    list().label(copy::ST_LOW()).items(Prop::bind(move || low().into_iter().map(|(_, n)| n).collect::<Vec<_>>())).empty(copy::ST_NONE())
                        .variant(Prop::bind(move || match props.variant.get() { StringCurrentVariant::Rows => ListVariant::Rows, StringCurrentVariant::Index => ListVariant::Index }))
                        .on_select(move |i: &u32| if let Some((n, _)) = low().get(*i as usize) { cx.emit(StringCurrentEvent::Open(*n as u32)) })
                )
        })
    })
}
