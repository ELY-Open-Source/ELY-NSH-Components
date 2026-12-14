//! 0596 DeliveryEstimate: a postcode field that, once checked, lists each delivery method beside the window it arrives in. (compose bb3b4726)

use ely_nsh_base::{ButtonVariant, DescriptionListVariant, PanelVariant, Size, StackVariant, TextVariant, button, description_list, panel, stack, text, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DeliveryEstimate`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DeliveryEstimateProps {
    /// The postcode to start with.
    #[prop(default)]
    pub code: Prop<SharedString>,
    /// The delivery methods.
    #[prop(default)]
    pub methods: Prop<Vec<SharedString>>,
    /// When each method arrives.
    #[prop(default)]
    pub windows: Prop<Vec<SharedString>>,
    /// Rows or cells.
    #[prop(default)]
    pub variant: Prop<DeliveryEstimateVariant>,
    /// The field's size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`DeliveryEstimate`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DeliveryEstimateVariant {
    /// Methods in rows.
    #[default]
    Rows,
    /// Methods in cells.
    Cells,
}

/// What a [`DeliveryEstimate`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DeliveryEstimateEvent {
    /// A postcode was checked.
    #[args(code)]
    Check(String),
}

/// a postcode field that, once checked, lists each delivery method beside the window it arrives in.
#[component]
pub fn DeliveryEstimate(props: DeliveryEstimateProps, cx: Scope<DeliveryEstimateEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let code = signal(SharedString::default());
            effect(move || code.set(props.code.get()));
            let checked = signal(false);
            let check = move || { checked.set(true); cx.emit(DeliveryEstimateEvent::Check(code.get().to_string())) };
            let result = dynamic(move || if checked.get() {
                description_list().title(SharedString::from(copy::DE_TO().replace("{code}", &code.get()))).terms(props.methods.get()).details(props.windows.get())
                    .variant(match props.variant.get() { DeliveryEstimateVariant::Rows => DescriptionListVariant::Rows, DeliveryEstimateVariant::Cells => DescriptionListVariant::Cells }).into_element()
            } else {
                text().text(copy::DE_HINT()).variant(TextVariant::Muted).into_element()
            });
            panel().title(copy::DE_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            text_field().label(copy::DE_CODE()).value(Prop::bind(move || code.get())).placeholder(copy::DE_PLACEHOLDER()).size(props.size)
                                .on_change(move |v: &String| { code.set(v.clone().into()); checked.set(false) }).on_submit(move |_: &String| check())
                        )
                        .child(
                            button().label(copy::DE_CHECK()).variant(ButtonVariant::Outline).size(props.size).on_press(move || check())
                        )
                )
                .child(
                    result
                )
        })
    })
}
