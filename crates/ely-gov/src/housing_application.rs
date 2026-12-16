//! 2518 HousingApplication: applying for public housing: the household and income, the kind of housing wanted, then a declaration, each in a section that opens in turn. (compose 5fb7f096)

use ely_nsh_base::{FormSectionVariant, FormVariant, NumberFieldVariant, NumberRange, checkbox, form, form_section, number_field, radio_group};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`HousingApplication`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct HousingApplicationProps {
    /// The kinds of housing.
    #[prop(default)]
    pub kinds: Prop<Vec<SharedString>>,
    /// Ruled or card sections.
    #[prop(default)]
    pub variant: Prop<HousingApplicationVariant>,
}

/// The looks of [`HousingApplication`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum HousingApplicationVariant {
    /// Ruled sections.
    #[default]
    Rule,
    /// Card sections.
    Card,
}

/// What a [`HousingApplication`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum HousingApplicationEvent {
    /// The application was sent.
    #[args(household, income, kind)]
    Submit(u32, f64, u32),
}

/// applying for public housing: the household and income, the kind of housing wanted, then a declaration, each in a section that opens in turn.
#[component]
pub fn HousingApplication(props: HousingApplicationProps, cx: Scope<HousingApplicationEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let size = signal(1.0f64);
            let income = signal(0.0f64);
            let kind = signal(0u32);
            let agreed = signal(false);
            let open = signal(0u32);
            let look = move || match props.variant.get() { HousingApplicationVariant::Rule => FormSectionVariant::Rule, HousingApplicationVariant::Card => FormSectionVariant::Card };
            let missing = move || if income.get() <= 0.0 { copy::HA_NEED_INCOME() } else if !agreed.get() { copy::HA_NEED_DECLARE() } else { SharedString::default() };
            form().title(copy::HA_TITLE()).submit(copy::HA_SEND()).invalid(Prop::bind(move || !missing().is_empty())).message(Prop::bind(move || SharedString::from(missing()))).variant(FormVariant::Bare)
                .on_submit(move || if missing().is_empty() { cx.emit(HousingApplicationEvent::Submit(size.get() as u32, income.get(), kind.get())) })
                .child(
                    form_section().title(copy::HA_HOUSEHOLD()).index("01").expanded(Prop::bind(move || open.get() == 0)).expand(copy::HA_EXPAND()).collapse(copy::HA_COLLAPSE()).variant(Prop::bind(look))
                        .on_toggle(move |b: &bool| if *b { open.set(0) })
                        .child(
                            number_field().label(copy::HA_SIZE()).value(Prop::bind(move || size.get())).range(NumberRange::new(1.0, 12.0, 1.0)).variant(NumberFieldVariant::Stepper).on_change(move |v: &f64| size.set(*v))
                        )
                        .child(
                            number_field().label(copy::HA_INCOME()).hint(copy::HA_INCOME_HINT()).value(Prop::bind(move || income.get())).range(NumberRange::new(0.0, 1000000.0, 100.0)).units(split(copy::HA_MONEY())).variant(NumberFieldVariant::Currency).on_change(move |v: &f64| income.set(*v))
                        )
                )
                .child(
                    form_section().title(copy::HA_HOUSING()).index("02").expanded(Prop::bind(move || open.get() == 1)).expand(copy::HA_EXPAND()).collapse(copy::HA_COLLAPSE()).variant(Prop::bind(look))
                        .on_toggle(move |b: &bool| if *b { open.set(1) })
                        .child(
                            radio_group().label(copy::HA_KIND()).items(props.kinds).value(Prop::bind(move || kind.get())).on_change(move |i: &u32| kind.set(*i))
                        )
                )
                .child(
                    form_section().title(copy::HA_DECLARE_TITLE()).index("03").expanded(Prop::bind(move || open.get() == 2)).expand(copy::HA_EXPAND()).collapse(copy::HA_COLLAPSE()).variant(Prop::bind(look))
                        .on_toggle(move |b: &bool| if *b { open.set(2) })
                        .child(
                            checkbox().label(copy::HA_DECLARE()).hint(copy::HA_DECLARE_HINT()).checked(Prop::bind(move || agreed.get())).on_change(move |b: &bool| agreed.set(*b))
                        )
                )
        })
    })
}
