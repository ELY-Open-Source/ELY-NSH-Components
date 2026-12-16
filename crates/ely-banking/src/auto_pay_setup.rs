//! 0565 AutoPaySetup: paying a loan or card automatically: switched on, how much, from which account and on which day of the month on a wheel. (compose e926d1c2)

use ely_nsh_base::{NumberFieldVariant, NumberRange, PickerWheelEvent, PickerWheelVariant, RadioGroupVariant, SelectItem, Size, form, number_field, picker_wheel, radio_group, select, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AutoPaySetup`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AutoPaySetupProps {
    /// The accounts it can pay from.
    #[prop(default)]
    pub accounts: Prop<Vec<SharedString>>,
    /// A drum or flat wheel.
    #[prop(default)]
    pub variant: Prop<AutoPaySetupVariant>,
    /// The fields' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`AutoPaySetup`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AutoPaySetupVariant {
    /// A drum wheel.
    #[default]
    Drum,
    /// A flat wheel.
    Flat,
}

/// What a [`AutoPaySetup`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AutoPaySetupEvent {
    /// The setup was saved.
    #[args(on, amount, fixed, account, day)]
    Save(bool, u32, f64, u32, u32),
}

/// paying a loan or card automatically: switched on, how much, from which account and on which day of the month on a wheel.
#[component]
pub fn AutoPaySetup(props: AutoPaySetupProps, cx: Scope<AutoPaySetupEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let on = signal(true);
            let amount = signal(0u32);
            let fixed = signal(0.0f64);
            let account = signal(Option::<SharedString>::None);
            let day = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let items = move || props.accounts.with(|a| a.iter().enumerate().map(|(i, n)| SelectItem::new(i.to_string(), n.clone())).collect::<Vec<_>>());
            form().title(copy::AU_TITLE()).submit(copy::AU_SAVE())
                .on_submit(move || cx.emit(AutoPaySetupEvent::Save(on.get(), amount.get(), fixed.get(), account.with(|a| a.as_ref().and_then(|v| v.parse().ok()).unwrap_or_default()), day.get() + 1)))
                .child(
                    switch().label(copy::AU_ON()).hint(copy::AU_ON_HINT()).on(copy::AU_YES()).off(copy::AU_NO()).checked(Prop::bind(move || on.get())).size(props.size)
                        .on_change(move |v: &bool| on.set(*v))
                )
                .child(
                    radio_group().label(copy::AU_AMOUNT()).items(split(copy::AU_AMOUNTS())).value(Prop::bind(move || amount.get())).variant(RadioGroupVariant::List).size(props.size)
                        .on_change(move |i: &u32| amount.set(*i))
                )
                .child(
                    number_field().label(copy::AU_FIXED()).value(Prop::bind(move || fixed.get())).range(NumberRange::new(0.0, 1e7, 1.0)).variant(NumberFieldVariant::Currency).size(props.size)
                        .disabled(Prop::bind(move || amount.get() != 2)).on_change(move |v: &f64| fixed.set(*v))
                )
                .child(
                    select().label(copy::AU_ACCOUNT()).items(Prop::bind(items)).value(Prop::bind(move || account.get())).placeholder(copy::AU_ACCOUNT_PICK()).size(props.size)
                        .on_change(move |v: &String| account.set(Some(v.clone().into())))
                )
                .child(
                    picker_wheel().label(copy::AU_DAY()).names(vec![SharedString::from(copy::AU_DAY())]).columns(vec![(1..=28).map(|d| SharedString::from(d.to_string())).collect::<Vec<_>>()])
                        .values(Prop::bind(move || vec![day.get()])).size(props.size)
                        .variant(Prop::bind(move || match props.variant.get() { AutoPaySetupVariant::Drum => PickerWheelVariant::Drum, AutoPaySetupVariant::Flat => PickerWheelVariant::Flat }))
                        .on_change(move |e: &PickerWheelEvent| { let PickerWheelEvent::Change(_, row) = e; day.set(*row) })
                )
        })
    })
}
