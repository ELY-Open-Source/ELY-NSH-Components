//! 1637 RouteOptions: the routes to choose from as cards, each with its time and length, and what to avoid. (compose eaaaed5c)

use ely_nsh_base::{ChipSelectVariant, RadioGroupVariant, Size, StackVariant, chip_select, radio_group, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RouteOptions`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RouteOptionsProps {
    /// Each route's time and length.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// The route chosen.
    #[prop(default)]
    pub value: Prop<u32>,
    /// What is avoided.
    #[prop(default)]
    pub avoid: Prop<Vec<SharedString>>,
    /// Outline or accent chips.
    #[prop(default)]
    pub variant: Prop<RouteOptionsVariant>,
}

/// The looks of [`RouteOptions`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RouteOptionsVariant {
    /// Outline chips.
    #[default]
    Outline,
    /// Accent chips.
    Accent,
}

/// What a [`RouteOptions`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RouteOptionsEvent {
    /// Another route was chosen.
    #[args(route)]
    Route(u32),
    /// What to avoid changed.
    #[args(avoid)]
    Avoid(Vec<String>),
}

/// the routes to choose from as cards, each with its time and length, and what to avoid.
#[component]
pub fn RouteOptions(props: RouteOptionsProps, cx: Scope<RouteOptionsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    radio_group().label(copy::RP_LABEL()).items(split(copy::RP_ROUTES())).hints(props.times).meta(split(copy::RP_TAGS())).value(props.value).variant(RadioGroupVariant::Card)
                        .on_change(move |i: &u32| cx.emit(RouteOptionsEvent::Route(*i)))
                )
                .child(
                    chip_select().label(copy::RP_AVOID()).items(split(copy::RP_AVOIDS())).value(props.avoid).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { RouteOptionsVariant::Outline => ChipSelectVariant::Outline, RouteOptionsVariant::Accent => ChipSelectVariant::Accent }))
                        .on_change(move |v: &Vec<String>| cx.emit(RouteOptionsEvent::Avoid(v.clone())))
                )
        })
    })
}
