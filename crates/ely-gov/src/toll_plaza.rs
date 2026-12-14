//! 2482 TollPlaza: a toll plaza: which lanes are open, vehicles through each lane this hour in bars, and the takings so far today. (compose 13cd6e1b)

use ely_nsh_base::{CheckboxGroupVariant, Size, StackVariant, bar_chart, checkbox_group, number_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TollPlaza`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TollPlazaProps {
    /// The lanes.
    #[prop(default)]
    pub lanes: Prop<Vec<SharedString>>,
    /// The lanes open.
    #[prop(default)]
    pub open: Prop<Vec<SharedString>>,
    /// Vehicles through each lane this hour.
    #[prop(default)]
    pub vehicles: Prop<Vec<f64>>,
    /// Takings today.
    #[prop(default)]
    pub takings: Prop<f64>,
    /// A list or cards.
    #[prop(default)]
    pub variant: Prop<TollPlazaVariant>,
}

/// The looks of [`TollPlaza`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TollPlazaVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`TollPlaza`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TollPlazaEvent {
    /// The open lanes changed.
    #[args(lanes)]
    Open(Vec<String>),
}

/// a toll plaza: which lanes are open, vehicles through each lane this hour in bars, and the takings so far today.
#[component]
pub fn TollPlaza(props: TollPlazaProps, cx: Scope<TollPlazaEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    checkbox_group().label(copy::TP_LANES()).items(props.lanes).value(props.open)
                        .variant(Prop::bind(move || match props.variant.get() { TollPlazaVariant::List => CheckboxGroupVariant::List, TollPlazaVariant::Card => CheckboxGroupVariant::Card }))
                        .on_change(move |v: &Vec<String>| cx.emit(TollPlazaEvent::Open(v.clone())))
                )
                .child(
                    bar_chart().label(copy::TP_TRAFFIC()).series(split(copy::TP_SERIES())).values(Prop::bind(move || vec![props.vehicles.get()])).categories(props.lanes).unit(copy::TP_UNIT())
                )
                .child(
                    number_display().value(props.takings).decimals(0).label(copy::TP_TAKINGS()).unit(copy::TP_MONEY()).size(Size::Large)
                )
        })
    })
}
