//! 0626 CompareTray: the products picked to compare, docked as removable tags with a compare key that wakes at two and opens them side by side. (compose bb3b4726)

use ely_nsh_base::{ButtonVariant, ComparisonVariant, PanelVariant, StackVariant, TagVariant, button, comparison, fullscreen_modal, panel, stack, tag};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CompareTray`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CompareTrayProps {
    /// The products picked.
    #[prop(default)]
    pub products: Prop<Vec<SharedString>>,
    /// What they are compared on.
    #[prop(default)]
    pub features: Prop<Vec<SharedString>>,
    /// Each feature's value per product.
    #[prop(default)]
    pub values: Prop<Vec<Vec<SharedString>>>,
    /// A table or columns.
    #[prop(default)]
    pub variant: Prop<CompareTrayVariant>,
}

/// The looks of [`CompareTray`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CompareTrayVariant {
    /// A table.
    #[default]
    Table,
    /// Columns.
    Columns,
}

/// What a [`CompareTray`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CompareTrayEvent {
    /// A product was taken out.
    #[args(index)]
    Remove(u32),
    /// A product was chosen from the comparison.
    #[args(index)]
    Pick(u32),
}

/// the products picked to compare, docked as removable tags with a compare key that wakes at two and opens them side by side.
#[component]
pub fn CompareTray(props: CompareTrayProps, cx: Scope<CompareTrayEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let open = signal(false);
            let tags = dynamic(move || stack().variant(StackVariant::Row).children(props.products.get().into_iter().enumerate().map(|(i, name)|
                tag().label(name).remove(copy::CP_REMOVE()).variant(TagVariant::Outline).on_remove(move || cx.emit(CompareTrayEvent::Remove(i as u32))))).into_element());
            panel().variant(PanelVariant::Inset).title(Prop::bind(move || SharedString::from(copy::CP_TITLE().replace("{n}", &props.products.with(|p| p.len()).to_string()))))
                .child(tags)
                .child(
                    button().label(copy::CP_COMPARE()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || props.products.with(|p| p.len() < 2))).on_press(move || open.set(true))
                )
                .child(
                    fullscreen_modal().open(Prop::bind(move || open.get())).title(copy::CP_SHEET()).close(copy::CP_CLOSE()).action(copy::CP_DONE()).on_action(move || open.set(false)).on_close(move || open.set(false))
                        .child(
                            comparison().label(copy::CP_SHEET()).products(props.products).features(props.features).values(props.values).recommended(copy::CP_BEST())
                                .variant(Prop::bind(move || match props.variant.get() { CompareTrayVariant::Table => ComparisonVariant::Table, CompareTrayVariant::Columns => ComparisonVariant::Columns }))
                                .on_select(move |i: &u32| { open.set(false); cx.emit(CompareTrayEvent::Pick(*i)) })
                        )
                )
        })
    })
}
