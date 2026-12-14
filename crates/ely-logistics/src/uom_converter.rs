//! 0757 UomConverter: a quantity turned from one unit of measure to another, each unit's size in base units listed below. (compose ad5a89da)

use ely_nsh_base::{DescriptionListVariant, DropdownMenuVariant, NumberRange, PanelVariant, Size, StackVariant, description_list, dropdown_menu, number_display, number_field, panel, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`UomConverter`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct UomConverterProps {
    /// The units of measure.
    #[prop(default)]
    pub units: Prop<Vec<SharedString>>,
    /// How many base units each holds.
    #[prop(default)]
    pub sizes: Prop<Vec<f64>>,
    /// Field or quiet menus.
    #[prop(default)]
    pub variant: Prop<UomConverterVariant>,
}

/// The looks of [`UomConverter`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum UomConverterVariant {
    /// Field menus.
    #[default]
    Field,
    /// Quiet menus.
    Quiet,
}

/// What a [`UomConverter`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum UomConverterEvent {
    /// The result changed.
    #[args(result)]
    Change(f64),
}

/// a quantity turned from one unit of measure to another, each unit's size in base units listed below.
#[component]
pub fn UomConverter(props: UomConverterProps, cx: Scope<UomConverterEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let qty = signal(1.0f64);
            let from = signal(1u32);
            let to = signal(0u32);
            let size = move |i: u32| props.sizes.with(|s| s.get(i as usize).copied().unwrap_or(1.0));
            let result = move || qty.get() * size(from.get()) / size(to.get()).max(f64::MIN_POSITIVE);
            let look = move || match props.variant.get() { UomConverterVariant::Field => DropdownMenuVariant::Field, UomConverterVariant::Quiet => DropdownMenuVariant::Quiet };
            panel().title(copy::UC_TITLE()).variant(PanelVariant::Inset)
                .child(
                    number_field().label(copy::UC_QTY()).value(Prop::bind(move || qty.get())).range(NumberRange::new(0.0, 999999.0, 1.0)).on_change(move |x: &f64| { qty.set(*x); cx.emit(UomConverterEvent::Change(result())) })
                )
                .child(
                    stack().variant(StackVariant::Fold)
                        .child(
                            dropdown_menu().label(copy::UC_FROM()).trigger(copy::UC_PICK()).items(props.units).value(Prop::bind(move || from.get())).checked(copy::UC_CHECKED()).variant(Prop::bind(look))
                                .on_change(move |i: &u32| { from.set(*i); cx.emit(UomConverterEvent::Change(result())) })
                        )
                        .child(
                            dropdown_menu().label(copy::UC_TO()).trigger(copy::UC_PICK()).items(props.units).value(Prop::bind(move || to.get())).checked(copy::UC_CHECKED()).variant(Prop::bind(look))
                                .on_change(move |i: &u32| { to.set(*i); cx.emit(UomConverterEvent::Change(result())) })
                        )
                )
                .child(
                    number_display().label(copy::UC_RESULT()).value(Prop::bind(result)).decimals(2).unit(Prop::bind(move || props.units.with(|u| u.get(to.get() as usize).cloned().unwrap_or_default()))).size(Size::Large)
                )
                .child(
                    description_list().title(copy::UC_SIZES()).terms(props.units).details(Prop::bind(move || props.sizes.get().into_iter().map(|s| SharedString::from(copy::UC_SIZE().replace("{n}", &format!("{s}")))).collect::<Vec<_>>())).variant(DescriptionListVariant::Cells)
                )
        })
    })
}
