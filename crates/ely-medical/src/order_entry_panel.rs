//! 0860 OrderEntryPanel: entering orders: an order found by typing, the orders added so far as rows that can be dropped, a priority for the set, and a key to sign them. (compose 3d84b62d)

use ely_nsh_base::{ButtonVariant, PanelVariant, SegmentedControlVariant, SelectItem, StackVariant, TagVariant, button, combobox, panel, segmented_control, stack, tag};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`OrderEntryPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct OrderEntryPanelProps {
    /// The orders that can be placed.
    #[prop(default)]
    pub catalog: Prop<Vec<SharedString>>,
    /// Outlined or solid priority keys.
    #[prop(default)]
    pub variant: Prop<OrderEntryPanelVariant>,
}

/// The looks of [`OrderEntryPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OrderEntryPanelVariant {
    /// Outlined keys.
    #[default]
    Outline,
    /// Solid keys.
    Solid,
}

/// What a [`OrderEntryPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OrderEntryPanelEvent {
    /// The orders were signed.
    #[args(orders, priority)]
    Sign(Vec<String>, u32),
}

/// entering orders: an order found by typing, the orders added so far as rows that can be dropped, a priority for the set, and a key to sign them.
#[component]
pub fn OrderEntryPanel(props: OrderEntryPanelProps, cx: Scope<OrderEntryPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let picked = signal(Vec::<String>::new());
            let priority = signal(0u32);
            let items = move || props.catalog.with(|c| c.iter().enumerate().map(|(i, x)| SelectItem::new(i.to_string(), x.clone())).collect::<Vec<_>>());
            let rows = dynamic(move || stack().variant(StackVariant::Column)
                .children(picked.get().into_iter().enumerate().map(|(i, o)| tag().label(o).remove(copy::OE_REMOVE()).variant(TagVariant::Rail).on_remove(move || picked.update(|p| { p.remove(i); }))))
                .into_element());
            panel().title(copy::OE_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    combobox().label(copy::OE_FIND()).items(Prop::bind(items)).placeholder(copy::OE_PLACEHOLDER()).empty(copy::OE_NONE())
                        .on_change(move |id: &String| { if let Some(o) = id.parse::<usize>().ok().and_then(|i| props.catalog.with(|c| c.get(i).map(|x| x.to_string()))) { picked.update(|p| if !p.contains(&o) { p.push(o) }) } })
                )
                .child(
                    rows
                )
                .child(
                    segmented_control().label(copy::OE_PRIORITY()).items(split(copy::OE_PRIORITIES())).value(Prop::bind(move || priority.get())).on_change(move |i: &u32| priority.set(*i))
                        .variant(Prop::bind(move || match props.variant.get() { OrderEntryPanelVariant::Outline => SegmentedControlVariant::Outline, OrderEntryPanelVariant::Solid => SegmentedControlVariant::Solid }))
                )
                .child(
                    button().label(copy::OE_SIGN()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || picked.with(|p| p.is_empty()))).on_press(move || cx.emit(OrderEntryPanelEvent::Sign(picked.get(), priority.get())))
                )
        })
    })
}
