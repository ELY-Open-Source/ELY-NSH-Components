//! 1790 BaggageOptions: bags to add: each bag as a card with its size and price, the size limits as plates, and a note on the weigh-in. (compose cd2e5442)

use ely_nsh_base::{CalloutVariant, CheckboxGroupVariant, SilkscreenLabelVariant, StackVariant, callout, checkbox_group, silkscreen_label, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BaggageOptions`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BaggageOptionsProps {
    /// The bags to add.
    #[prop(default)]
    pub bags: Prop<Vec<SharedString>>,
    /// A line under each bag: its size and weight.
    #[prop(default)]
    pub sizes: Prop<Vec<SharedString>>,
    /// Each bag's price, as shown.
    #[prop(default)]
    pub prices: Prop<Vec<SharedString>>,
    /// The bags added.
    #[prop(default)]
    pub value: Prop<Vec<SharedString>>,
    /// Cards or a list.
    #[prop(default)]
    pub variant: Prop<BaggageOptionsVariant>,
}

/// The looks of [`BaggageOptions`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BaggageOptionsVariant {
    /// Cards.
    #[default]
    Cards,
    /// A list.
    List,
}

/// What a [`BaggageOptions`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BaggageOptionsEvent {
    /// The bags added changed.
    #[args(bags)]
    Change(Vec<String>),
}

/// bags to add: each bag as a card with its size and price, the size limits as plates, and a note on the weigh-in.
#[component]
pub fn BaggageOptions(props: BaggageOptionsProps, cx: Scope<BaggageOptionsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    checkbox_group().label(copy::BO_LABEL()).items(props.bags).hints(props.sizes).meta(props.prices).value(props.value)
                        .variant(Prop::bind(move || match props.variant.get() { BaggageOptionsVariant::Cards => CheckboxGroupVariant::Card, BaggageOptionsVariant::List => CheckboxGroupVariant::List }))
                        .on_change(move |v: &Vec<String>| cx.emit(BaggageOptionsEvent::Change(v.clone())))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            silkscreen_label().text(copy::BO_CABIN_SIZE()).variant(SilkscreenLabelVariant::Bracket)
                        )
                        .child(
                            silkscreen_label().text(copy::BO_HOLD_SIZE()).variant(SilkscreenLabelVariant::Arrow)
                        )
                )
                .child(
                    callout().title(copy::BO_NOTE()).body(copy::BO_NOTE_BODY()).variant(CalloutVariant::Note)
                )
        })
    })
}
