//! 2118 StatAllocation: spending points on attributes: the points left, each attribute with keys to add or take back a point, and keys to confirm or start over. (compose d6285785)

use ely_nsh_base::{ButtonVariant, CounterVariant, HeadingVariant, IconButtonVariant, IconGlyph, Size, StackVariant, button, counter, heading, icon_button, label, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`StatAllocation`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StatAllocationProps {
    /// Each attribute before spending.
    #[prop(default)]
    pub base: Prop<Vec<u32>>,
    /// Points to spend.
    #[prop(default)]
    pub points: Prop<u32>,
    /// Cells or ink digits.
    #[prop(default)]
    pub variant: Prop<StatAllocationVariant>,
}

/// The looks of [`StatAllocation`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StatAllocationVariant {
    /// Cells.
    #[default]
    Cells,
    /// Ink digits.
    Ink,
}

/// What a [`StatAllocation`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StatAllocationEvent {
    /// The spend was confirmed.
    #[args(values)]
    Confirm(Vec<u32>),
}

/// spending points on attributes: the points left, each attribute with keys to add or take back a point, and keys to confirm or start over.
#[component]
pub fn StatAllocation(props: StatAllocationProps, cx: Scope<StatAllocationEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let added = signal(Vec::<u32>::new());
            let spent = move || added.with(|a| a.iter().sum::<u32>());
            let bump = move |i: usize, d: i32| added.update(|a| { if a.len() <= i { a.resize(i + 1, 0) } if d > 0 && a.iter().sum::<u32>() < props.points.get_untracked() { a[i] += 1 } else if d < 0 && a[i] > 0 { a[i] -= 1 } });
            let rows = dynamic(move || stack().variant(StackVariant::Column).children(ely_nsh_base::copy::parts(copy::SA_NAMES()).into_iter().enumerate().map(move |(i, n)| {
              stack().variant(StackVariant::Row)
                .child(label().text(n.clone()))
                .child(icon_button().glyph(IconGlyph::Minus).label(SharedString::from(copy::SA_LESS().replace("{name}", &n))).variant(IconButtonVariant::Outline).size(Size::Small).on_press(move || bump(i, -1)))
                .child(counter().label(n.clone()).places(2u32).value(Prop::bind(move || props.base.with(|b| b.get(i).copied().unwrap_or(0)) + added.with(|a| a.get(i).copied().unwrap_or(0))))
                  .variant(match props.variant.get() { StatAllocationVariant::Cells => CounterVariant::Cells, StatAllocationVariant::Ink => CounterVariant::Ink }))
                .child(icon_button().glyph(IconGlyph::Plus).label(SharedString::from(copy::SA_MORE().replace("{name}", &n))).variant(IconButtonVariant::Outline).size(Size::Small).on_press(move || bump(i, 1)))
                .into_element()
            }).collect::<Vec<_>>()).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::SA_TITLE()).variant(HeadingVariant::Section)
                        .index(Prop::bind(move || SharedString::from(copy::SA_LEFT().replace("{n}", &(props.points.get().saturating_sub(spent())).to_string()))))
                )
                .child(
                    rows
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::SA_RESET()).variant(ButtonVariant::Quiet).on_press(move || added.set(Vec::new()))
                        )
                        .child(
                            button().label(copy::SA_CONFIRM()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || spent() == 0))
                                .on_press(move || cx.emit(StatAllocationEvent::Confirm(props.base.with(|b| (0..b.len().max(6)).map(|i| b.get(i).copied().unwrap_or(0) + added.with(|a| a.get(i).copied().unwrap_or(0))).collect()))))
                        )
                )
        })
    })
}
