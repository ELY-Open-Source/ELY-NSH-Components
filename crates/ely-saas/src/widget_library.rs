//! 1075 WidgetLibrary: the widgets that can be added to a dashboard: views by kind with how many of each, and a list of widgets with what each shows; choosing one adds it. (compose ffc44666)

use ely_nsh_base::{ListVariant, Size, StackVariant, list, segmented_nav, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WidgetLibrary`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WidgetLibraryProps {
    /// The widgets.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// What each widget shows.
    #[prop(default)]
    pub descriptions: Prop<Vec<SharedString>>,
    /// Each widget's kind: 0 chart, 1 table, 2 text.
    #[prop(default)]
    pub kinds: Prop<Vec<u32>>,
    /// Plain or numbered rows.
    #[prop(default)]
    pub variant: Prop<WidgetLibraryVariant>,
}

/// The looks of [`WidgetLibrary`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WidgetLibraryVariant {
    /// Plain rows.
    #[default]
    Rows,
    /// Numbered rows.
    Index,
}

/// What a [`WidgetLibrary`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WidgetLibraryEvent {
    /// A widget was chosen to add.
    #[args(widget)]
    Add(u32),
}

/// the widgets that can be added to a dashboard: views by kind with how many of each, and a list of widgets with what each shows; choosing one adds it.
#[component]
pub fn WidgetLibrary(props: WidgetLibraryProps, cx: Scope<WidgetLibraryEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let view = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let keep = move || props.kinds.with(|k| k.iter().enumerate().filter(|(_, x)| view.get() == 0 || **x + 1 == view.get()).map(|(i, _)| i).collect::<Vec<_>>());
            let counts = move || props.kinds.with(|k| (0..4u32).map(|v| SharedString::from(k.iter().filter(|x| v == 0 || **x + 1 == v).count().to_string())).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    segmented_nav().label(copy::WL_KINDS_LABEL()).items(split(copy::WL_KINDS())).counts(Prop::bind(counts)).current(Prop::bind(move || view.get())).size(Size::Small).on_change(move |i: &u32| view.set(*i))
                )
                .child(
                    list().label(copy::WL_LABEL()).empty(copy::WL_EMPTY())
                        .items(Prop::bind(move || props.names.with(|n| keep().into_iter().filter_map(|i| n.get(i).cloned()).collect::<Vec<_>>())))
                        .descriptions(Prop::bind(move || props.descriptions.with(|d| keep().into_iter().map(|i| d.get(i).cloned().unwrap_or_default()).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { WidgetLibraryVariant::Rows => ListVariant::Rows, WidgetLibraryVariant::Index => ListVariant::Index }))
                        .on_select(move |i: &u32| { if let Some(at) = keep().get(*i as usize) { cx.emit(WidgetLibraryEvent::Add(*at as u32)) } })
                )
        })
    })
}
