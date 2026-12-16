//! 1058 ProductTourStep: one stop of a product tour: a bubble pointing at a control with what it does, dots for the stops, and keys to go back, on or finish. (compose ffc44666)

use ely_nsh_base::{CoachmarkVariant, Size, StackVariant, button_group, coachmark, page_dots, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ProductTourStep`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ProductTourStepProps {
    /// The controls the stops point at.
    #[prop(default)]
    pub targets: Prop<Vec<SharedString>>,
    /// Each stop's title.
    #[prop(default)]
    pub titles: Prop<Vec<SharedString>>,
    /// Each stop's explanation.
    #[prop(default)]
    pub bodies: Prop<Vec<SharedString>>,
    /// A card or ink bubble.
    #[prop(default)]
    pub variant: Prop<ProductTourStepVariant>,
}

/// The looks of [`ProductTourStep`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ProductTourStepVariant {
    /// A card bubble.
    #[default]
    Card,
    /// An ink bubble.
    Ink,
}

/// What a [`ProductTourStep`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ProductTourStepEvent {
    /// The tour moved to a stop.
    #[args(stop)]
    Step(u32),
    /// The last stop was passed.
    Finish,
}

/// one stop of a product tour: a bubble pointing at a control with what it does, dots for the stops, and keys to go back, on or finish.
#[component]
pub fn ProductTourStep(props: ProductTourStepProps, cx: Scope<ProductTourStepEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(0u32);
            let total = move || props.targets.with(|t| t.len() as u32);
            let pick = move |v: &Prop<Vec<SharedString>>| v.with(|x| x.get(at.get() as usize).cloned().unwrap_or_default());
            let go = move |i: u32| { if i >= total() { cx.emit(ProductTourStepEvent::Finish) } else { at.set(i); cx.emit(ProductTourStepEvent::Step(i)) } };
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    coachmark().target(Prop::bind(move || pick(&props.targets))).title(Prop::bind(move || pick(&props.titles))).body(Prop::bind(move || pick(&props.bodies))).dismiss(copy::PT_GOT())
                        .variant(Prop::bind(move || match props.variant.get() { ProductTourStepVariant::Card => CoachmarkVariant::Card, ProductTourStepVariant::Ink => CoachmarkVariant::Ink }))
                        .on_dismiss(move || go(at.get() + 1))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            page_dots().total(Prop::bind(total)).value(Prop::bind(move || at.get())).label(copy::PT_PLACE()).item_label(copy::PT_DOT()).size(Size::Small).on_change(move |i: &u32| go(*i))
                        )
                        .child(
                            button_group().label(copy::PT_MOVE()).items(split(copy::PT_KEYS())).size(Size::Small).on_press(move |i: &u32| if *i == 0 { go(at.get().saturating_sub(1)) } else { go(at.get() + 1) })
                        )
                )
        })
    })
}
