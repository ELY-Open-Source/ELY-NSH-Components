//! 1315 ModMatrix: what modulates what: a table of routes from source to target with an amount, and a row to add a route. (compose 39f40aa2)

use ely_nsh_base::{ButtonVariant, DataTableVariant, NumberRange, Size, SliderVariant, StackVariant, button, data_table, dropdown_menu, slider, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ModMatrix`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ModMatrixProps {
    /// The modulation sources.
    #[prop(default)]
    pub sources: Prop<Vec<SharedString>>,
    /// The settings they can move.
    #[prop(default)]
    pub targets: Prop<Vec<SharedString>>,
    /// The routes: source, target, amount.
    #[prop(default)]
    pub routes: Prop<Vec<Vec<SharedString>>>,
    /// Outline or striped table.
    #[prop(default)]
    pub variant: Prop<ModMatrixVariant>,
}

/// The looks of [`ModMatrix`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ModMatrixVariant {
    /// An outlined table.
    #[default]
    Outline,
    /// A striped table.
    Striped,
}

/// What a [`ModMatrix`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ModMatrixEvent {
    /// A route was added.
    #[args(source, target, amount)]
    Add(u32, u32, f64),
    /// A route was chosen.
    #[args(route)]
    Select(u32),
}

/// what modulates what: a table of routes from source to target with an amount, and a row to add a route.
#[component]
pub fn ModMatrix(props: ModMatrixProps, cx: Scope<ModMatrixEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let from = signal(0u32);
            let to = signal(0u32);
            let depth = signal(0.5f64);
            stack().variant(StackVariant::Column)
                .child(
                    data_table().label(copy::MT_TABLE()).columns(split(copy::MT_COLUMNS())).rows(props.routes).empty(copy::MT_EMPTY()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { ModMatrixVariant::Outline => DataTableVariant::Outline, ModMatrixVariant::Striped => DataTableVariant::Striped }))
                        .on_select(move |i: &u32| cx.emit(ModMatrixEvent::Select(*i)))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            dropdown_menu().label(copy::MT_SOURCE()).trigger(copy::MT_SOURCE_PICK()).checked(copy::MT_CHECKED()).items(props.sources).value(Prop::bind(move || from.get())).size(Size::Small).on_change(move |i: &u32| from.set(*i))
                        )
                        .child(
                            dropdown_menu().label(copy::MT_TARGET()).trigger(copy::MT_TARGET_PICK()).checked(copy::MT_CHECKED()).items(props.targets).value(Prop::bind(move || to.get())).size(Size::Small).on_change(move |i: &u32| to.set(*i))
                        )
                        .child(
                            slider().label(copy::MT_AMOUNT()).format(copy::MT_AMOUNT_VALUE()).value(Prop::bind(move || vec![depth.get()])).range(NumberRange::new(-1.0, 1.0, 0.05)).variant(SliderVariant::Bar).size(Size::Small).on_change(move |v: &Vec<f64>| depth.set(v.first().copied().unwrap_or(0.0)))
                        )
                        .child(
                            button().label(copy::MT_ADD()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(ModMatrixEvent::Add(from.get(), to.get(), depth.get())))
                        )
                )
        })
    })
}
