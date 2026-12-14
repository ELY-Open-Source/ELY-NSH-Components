//! 0786 CashOnDeliveryPanel: collecting payment at the door: the amount due, cash or card picked, cash tendered and the change worked out, collected once enough is given. (compose ad5a89da)

use ely_nsh_base::{ButtonVariant, NumberFieldVariant, NumberRange, PanelVariant, SegmentedControlVariant, Size, StackVariant, button, number_display, number_field, panel, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CashOnDeliveryPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CashOnDeliveryPanelProps {
    /// The amount due.
    #[prop(default)]
    pub due: Prop<f64>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Outlined or solid method keys.
    #[prop(default)]
    pub variant: Prop<CashOnDeliveryPanelVariant>,
}

/// The looks of [`CashOnDeliveryPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CashOnDeliveryPanelVariant {
    /// Outlined keys.
    #[default]
    Outline,
    /// Solid keys.
    Solid,
}

/// What a [`CashOnDeliveryPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CashOnDeliveryPanelEvent {
    /// Payment was collected.
    #[args(method, tendered)]
    Collect(u32, f64),
}

/// collecting payment at the door: the amount due, cash or card picked, cash tendered and the change worked out, collected once enough is given.
#[component]
pub fn CashOnDeliveryPanel(props: CashOnDeliveryPanelProps, cx: Scope<CashOnDeliveryPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let method = signal(0u32);
            let given = signal(0.0f64);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let enough = move || method.get() == 1 || given.get() >= props.due.get();
            let cash = dynamic(move || if method.get() == 1 { stack().into_element() } else {
                stack().variant(StackVariant::Column)
                    .child(number_field().label(copy::CO_GIVEN()).value(given.get()).range(NumberRange::new(0.0, 99999.0, 0.5)).variant(NumberFieldVariant::Currency).on_change(move |x: &f64| given.set(*x)))
                    .child(number_display().label(copy::CO_CHANGE()).value((given.get() - props.due.get()).max(0.0)).decimals(2).unit(props.currency.get()))
                    .into_element()
            });
            panel().title(copy::CO_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    number_display().label(copy::CO_DUE()).value(props.due).decimals(2).unit(props.currency).size(Size::Large)
                )
                .child(
                    segmented_control().label(copy::CO_METHOD()).items(split(copy::CO_METHODS())).value(Prop::bind(move || method.get())).on_change(move |i: &u32| method.set(*i))
                        .variant(Prop::bind(move || match props.variant.get() { CashOnDeliveryPanelVariant::Outline => SegmentedControlVariant::Outline, CashOnDeliveryPanelVariant::Solid => SegmentedControlVariant::Solid }))
                )
                .child(
                    cash
                )
                .child(
                    button().label(copy::CO_COLLECT()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || !enough())).on_press(move || cx.emit(CashOnDeliveryPanelEvent::Collect(method.get(), given.get())))
                )
        })
    })
}
