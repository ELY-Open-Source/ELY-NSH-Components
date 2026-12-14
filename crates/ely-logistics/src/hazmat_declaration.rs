//! 0719 HazmatDeclaration: declaring dangerous goods: a switch says the parcel holds some, then the class, the UN number, the quantity and the packing checks appear; declared once all are ticked. (compose ad5a89da)

use ely_nsh_base::{ButtonVariant, CheckboxGroupVariant, NumberFieldVariant, NumberRange, PanelVariant, StackVariant, TextVariant, button, checkbox_group, dropdown_menu, masked_input, number_field, panel, stack, switch, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`HazmatDeclaration`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct HazmatDeclarationProps {
    /// The UN number to start with.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Check rows or cards.
    #[prop(default)]
    pub variant: Prop<HazmatDeclarationVariant>,
}

/// The looks of [`HazmatDeclaration`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum HazmatDeclarationVariant {
    /// Check rows.
    #[default]
    List,
    /// Check cards.
    Card,
}

/// What a [`HazmatDeclaration`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum HazmatDeclarationEvent {
    /// The goods were declared: class, UN number, quantity.
    #[args(declaration)]
    Declare(Vec<String>),
}

/// declaring dangerous goods: a switch says the parcel holds some, then the class, the UN number, the quantity and the packing checks appear; declared once all are ticked.
#[component]
pub fn HazmatDeclaration(props: HazmatDeclarationProps, cx: Scope<HazmatDeclarationEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let holds = signal(false);
            let class = signal(0u32);
            let un = signal(String::new());
            effect(move || un.set(props.value.get().to_string()));
            let qty = signal(1.0f64);
            let ticked = signal(Vec::<SharedString>::new());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let ready = move || ticked.with(|t| t.len()) == split(copy::HZ_CHECKS()).len() && un.with(|u| u.len()) == 4;
            let goods = dynamic(move || if !holds.get() { text().text(copy::HZ_NONE()).variant(TextVariant::Muted).into_element() } else {
                stack().variant(StackVariant::Column)
                    .child(dropdown_menu().label(copy::HZ_CLASS()).trigger(copy::HZ_PICK()).items(split(copy::HZ_CLASSES())).value(class.get()).checked(copy::HZ_CHECKED()).on_change(move |i: &u32| class.set(*i)))
                    .child(masked_input().label(copy::HZ_UN()).value(un.get()).mask(copy::HZ_MASK()).hint(copy::HZ_UN_HINT()).on_change(move |v: &String| un.set(v.clone())))
                    .child(number_field().label(copy::HZ_QTY()).value(qty.get()).units(split(copy::HZ_UNITS())).range(NumberRange::new(0.1, 500.0, 0.1)).variant(NumberFieldVariant::Unit).on_change(move |x: &f64| qty.set(*x)))
                    .child(checkbox_group().label(copy::HZ_PACKING()).items(split(copy::HZ_CHECKS())).value(ticked.get())
                        .variant(match props.variant.get() { HazmatDeclarationVariant::List => CheckboxGroupVariant::List, HazmatDeclarationVariant::Card => CheckboxGroupVariant::Card })
                        .on_change(move |v: &Vec<String>| ticked.set(v.iter().map(|s| SharedString::from(s.clone())).collect())))
                    .child(button().label(copy::HZ_DECLARE()).variant(ButtonVariant::Primary).disabled(!ready())
                        .on_press(move || cx.emit(HazmatDeclarationEvent::Declare(vec![split(copy::HZ_CLASSES()).get(class.get() as usize).map(|c| c.to_string()).unwrap_or_default(), un.get(), format!("{:.1}", qty.get())]))))
                    .into_element()
            });
            panel().title(copy::HZ_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    switch().label(copy::HZ_HOLDS()).hint(copy::HZ_HOLDS_HINT()).on(copy::HZ_ON()).off(copy::HZ_OFF()).checked(Prop::bind(move || holds.get())).on_change(move |v: &bool| holds.set(*v))
                )
                .child(
                    goods
                )
        })
    })
}
