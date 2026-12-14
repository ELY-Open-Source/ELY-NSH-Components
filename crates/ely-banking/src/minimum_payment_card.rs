//! 0525 MinimumPaymentCard: paying a card bill: the minimum, the full statement or another amount as cards, a countdown to the due date, then pay. (compose 4b766c6f)

use ely_nsh_base::{ButtonVariant, CountdownVariant, NumberFieldVariant, NumberRange, RadioGroupVariant, StackVariant, button, countdown, number_field, radio_group, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MinimumPaymentCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MinimumPaymentCardProps {
    /// The minimum due.
    #[prop(default)]
    pub minimum: Prop<f64>,
    /// The statement balance.
    #[prop(default)]
    pub statement: Prop<f64>,
    /// The due moment, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub due: Prop<f64>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Segmented or inline countdown.
    #[prop(default)]
    pub variant: Prop<MinimumPaymentCardVariant>,
}

/// The looks of [`MinimumPaymentCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MinimumPaymentCardVariant {
    /// A segmented countdown.
    #[default]
    Segments,
    /// An inline countdown.
    Inline,
}

/// What a [`MinimumPaymentCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MinimumPaymentCardEvent {
    /// The payment was made.
    #[args(amount)]
    Pay(f64),
}

/// paying a card bill: the minimum, the full statement or another amount as cards, a countdown to the due date, then pay.
#[component]
pub fn MinimumPaymentCard(props: MinimumPaymentCardProps, cx: Scope<MinimumPaymentCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let choice = signal(0u32);
            let other = signal(0.0f64);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let amount = move || match choice.get() { 0 => props.minimum.get(), 1 => props.statement.get(), _ => other.get() };
            stack().variant(StackVariant::Column)
                .child(
                    countdown().label(copy::MP_DUE()).target(props.due).units(split(copy::MP_UNITS())).done(copy::MP_OVERDUE())
                        .variant(Prop::bind(move || match props.variant.get() { MinimumPaymentCardVariant::Segments => CountdownVariant::Segments, MinimumPaymentCardVariant::Inline => CountdownVariant::Inline }))
                )
                .child(
                    radio_group().label(copy::MP_AMOUNT()).items(split(copy::MP_CHOICES())).variant(RadioGroupVariant::Card).value(Prop::bind(move || choice.get()))
                        .meta(Prop::bind(move || vec![format!("{:.2}", props.minimum.get()).into(), format!("{:.2}", props.statement.get()).into(), SharedString::default()]))
                        .on_change(move |i: &u32| choice.set(*i))
                )
                .child(
                    number_field().label(copy::MP_OTHER()).value(Prop::bind(move || other.get())).range(NumberRange::new(0.0, 1e7, 0.01)).variant(NumberFieldVariant::Currency)
                        .disabled(Prop::bind(move || choice.get() != 2)).on_change(move |v: &f64| other.set(*v))
                )
                .child(
                    button().label(copy::MP_PAY()).variant(ButtonVariant::Primary).on_press(move || cx.emit(MinimumPaymentCardEvent::Pay(amount())))
                )
        })
    })
}
