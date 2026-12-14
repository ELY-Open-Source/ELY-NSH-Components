//! 2116 LootWindow: what a fallen foe or chest dropped: the items with their rarity to tick, a key to take the ticked ones and one to take everything. (compose d6285785)

use ely_nsh_base::{ButtonVariant, CheckboxGroupVariant, PanelVariant, StackVariant, button, checkbox_group, panel, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LootWindow`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LootWindowProps {
    /// What dropped them.
    #[prop(default)]
    pub source: Prop<SharedString>,
    /// The items.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// Each item's rarity.
    #[prop(default)]
    pub tiers: Prop<Vec<SharedString>>,
    /// A list or cards.
    #[prop(default)]
    pub variant: Prop<LootWindowVariant>,
}

/// The looks of [`LootWindow`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LootWindowVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`LootWindow`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LootWindowEvent {
    /// The ticked items were taken.
    #[args(items)]
    Take(Vec<String>),
    /// Everything was taken.
    TakeAll,
}

/// what a fallen foe or chest dropped: the items with their rarity to tick, a key to take the ticked ones and one to take everything.
#[component]
pub fn LootWindow(props: LootWindowProps, cx: Scope<LootWindowEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let ticked = signal(Vec::<String>::new());
            panel().title(props.source).variant(PanelVariant::Ruled)
                .meta(Prop::bind(move || SharedString::from(copy::LW_COUNT().replace("{n}", &props.items.with(|i| i.len()).to_string()))))
                .child(
                    checkbox_group().label(copy::LW_TITLE()).items(props.items).meta(props.tiers).value(Prop::bind(move || ticked.get().into_iter().map(SharedString::from).collect::<Vec<_>>()))
                        .variant(Prop::bind(move || match props.variant.get() { LootWindowVariant::List => CheckboxGroupVariant::List, LootWindowVariant::Card => CheckboxGroupVariant::Card }))
                        .on_change(move |v: &Vec<String>| ticked.set(v.clone()))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::LW_TAKE()).variant(ButtonVariant::Outline).disabled(Prop::bind(move || ticked.with(|t| t.is_empty()))).on_press(move || cx.emit(LootWindowEvent::Take(ticked.get_untracked())))
                        )
                        .child(
                            button().label(copy::LW_TAKE_ALL()).variant(ButtonVariant::Primary).on_press(move || cx.emit(LootWindowEvent::TakeAll))
                        )
                )
        })
    })
}
