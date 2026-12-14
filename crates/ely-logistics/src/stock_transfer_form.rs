//! 0748 StockTransferForm: moving stock between warehouses: from and to picked on menus, the SKU, the quantity and the ship date; the same warehouse twice is refused before it goes. (compose ad5a89da)

use ely_nsh_base::{CalloutVariant, DatePickerVariant, FormVariant, NumberFieldVariant, NumberRange, Size, callout, date_picker, dropdown_menu, form, number_field, stack, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`StockTransferForm`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StockTransferFormProps {
    /// The warehouses.
    #[prop(default)]
    pub warehouses: Prop<Vec<SharedString>>,
    /// A sheet or bare form.
    #[prop(default)]
    pub variant: Prop<StockTransferFormVariant>,
}

/// The looks of [`StockTransferForm`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StockTransferFormVariant {
    /// A sheet.
    #[default]
    Sheet,
    /// A bare form.
    Bare,
}

/// What a [`StockTransferForm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StockTransferFormEvent {
    /// The transfer was sent.
    #[args(from, to, sku, quantity)]
    Transfer(u32, u32, String, f64),
}

/// moving stock between warehouses: from and to picked on menus, the SKU, the quantity and the ship date; the same warehouse twice is refused before it goes.
#[component]
pub fn StockTransferForm(props: StockTransferFormProps, cx: Scope<StockTransferFormEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let from = signal(0u32);
            let to = signal(1u32);
            let sku = signal(String::new());
            let qty = signal(1.0f64);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let same = move || from.get() == to.get();
            let refusal = dynamic(move || if same() { callout().title(copy::TF_SAME()).body(copy::TF_SAME_BODY()).variant(CalloutVariant::Warning).into_element() } else { stack().into_element() });
            form().title(copy::TF_TITLE()).submit(copy::TF_SEND()).invalid(Prop::bind(same))
                .variant(Prop::bind(move || match props.variant.get() { StockTransferFormVariant::Sheet => FormVariant::Sheet, StockTransferFormVariant::Bare => FormVariant::Bare }))
                .on_submit(move || if !same() { cx.emit(StockTransferFormEvent::Transfer(from.get(), to.get(), sku.get(), qty.get())) })
                .child(
                    dropdown_menu().label(copy::TF_FROM()).trigger(copy::TF_PICK()).items(props.warehouses).value(Prop::bind(move || from.get())).checked(copy::TF_CHECKED()).on_change(move |i: &u32| from.set(*i))
                )
                .child(
                    dropdown_menu().label(copy::TF_TO()).trigger(copy::TF_PICK()).items(props.warehouses).value(Prop::bind(move || to.get())).checked(copy::TF_CHECKED()).on_change(move |i: &u32| to.set(*i))
                )
                .child(
                    refusal
                )
                .child(
                    text_field().label(copy::TF_SKU()).placeholder(copy::TF_SKU_HINT()).on_change(move |v: &String| sku.set(v.clone()))
                )
                .child(
                    number_field().label(copy::TF_QTY()).value(Prop::bind(move || qty.get())).range(NumberRange::new(1.0, 99999.0, 1.0)).variant(NumberFieldVariant::Stepper).on_change(move |x: &f64| qty.set(*x))
                )
                .child(
                    date_picker().label(copy::TF_DATE()).keys(split(copy::TF_KEYS())).weekdays(split(copy::TF_WEEKDAYS())).months(split(copy::TF_MONTHS())).variant(DatePickerVariant::Single).size(Size::Small)
                )
        })
    })
}
