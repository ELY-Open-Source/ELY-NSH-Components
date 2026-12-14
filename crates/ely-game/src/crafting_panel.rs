//! 2115 CraftingPanel: crafting: the recipes to pick from, what the chosen one needs against what is held, how many to make, and a craft key held back until everything is there. (compose d6285785)

use ely_nsh_base::{ButtonVariant, ListVariant, NumberFieldVariant, NumberRange, ProgressBarVariant, Size, StackVariant, button, list, number_field, progress_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CraftingPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CraftingPanelProps {
    /// The recipes.
    #[prop(default)]
    pub recipes: Prop<Vec<SharedString>>,
    /// What the chosen recipe needs.
    #[prop(default)]
    pub materials: Prop<Vec<SharedString>>,
    /// How many of each are held.
    #[prop(default)]
    pub have: Prop<Vec<u32>>,
    /// How many of each one needs.
    #[prop(default)]
    pub need: Prop<Vec<u32>>,
    /// Fill or cell bars.
    #[prop(default)]
    pub variant: Prop<CraftingPanelVariant>,
}

/// The looks of [`CraftingPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CraftingPanelVariant {
    /// Fill bars.
    #[default]
    Fill,
    /// Cell bars.
    Cells,
}

/// What a [`CraftingPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CraftingPanelEvent {
    /// A recipe was picked.
    #[args(recipe)]
    Recipe(u32),
    /// The craft key was pressed with a count.
    #[args(count)]
    Craft(u32),
}

/// crafting: the recipes to pick from, what the chosen one needs against what is held, how many to make, and a craft key held back until everything is there.
#[component]
pub fn CraftingPanel(props: CraftingPanelProps, cx: Scope<CraftingPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let qty = signal(1.0f64);
            let short = move |i: usize, q: u32| props.have.with(|h| h.get(i).copied().unwrap_or(0)) < props.need.with(|n| n.get(i).copied().unwrap_or(0)) * q;
            let rows = dynamic(move || stack().variant(StackVariant::Column).children(props.materials.get().into_iter().enumerate().map(move |(i, m)| {
              let (h, n) = (props.have.with(|h| h.get(i).copied().unwrap_or(0)), props.need.with(|n| n.get(i).copied().unwrap_or(0)) * qty.get() as u32);
              progress_bar().label(SharedString::from(copy::CP_NEEDS().replace("{item}", &m).replace("{have}", &h.to_string()).replace("{need}", &n.to_string())))
                .value(if n == 0 { 100.0 } else { (h as f64 / n as f64 * 100.0).min(100.0) }).size(Size::Small)
                .variant(match props.variant.get() { CraftingPanelVariant::Fill => ProgressBarVariant::Fill, CraftingPanelVariant::Cells => ProgressBarVariant::Cells }).into_element()
            }).collect::<Vec<_>>()).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    list().label(copy::CP_RECIPES()).items(props.recipes).variant(ListVariant::Rows).size(Size::Small).on_select(move |i: &u32| cx.emit(CraftingPanelEvent::Recipe(*i)))
                )
                .child(
                    rows
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            number_field().label(copy::CP_QTY()).value(Prop::bind(move || qty.get())).range(NumberRange::new(1.0, 99.0, 1.0)).variant(NumberFieldVariant::Stepper).size(Size::Small)
                                .on_change(move |v: &f64| { qty.set(*v) })
                        )
                        .child(
                            button().label(copy::CP_CRAFT()).variant(ButtonVariant::Primary)
                                .disabled(Prop::bind(move || { let q = qty.get() as u32; props.materials.with(|m| (0..m.len()).any(|i| short(i, q))) }))
                                .on_press(move || cx.emit(CraftingPanelEvent::Craft(qty.get_untracked() as u32)))
                        )
                )
        })
    })
}
