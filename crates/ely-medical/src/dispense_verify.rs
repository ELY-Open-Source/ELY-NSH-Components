//! 0904 DispenseVerify: the last check before handing over a medicine: the pack's barcode typed or scanned and matched to the prescription on a lamp, the five rights ticked, and a key to verify once all agree. (compose 7c58d73b)

use ely_nsh_base::{ButtonVariant, CheckboxGroupVariant, LedIndicatorVariant, PanelVariant, button, checkbox_group, led_indicator, panel, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DispenseVerify`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DispenseVerifyProps {
    /// The barcode the prescription calls for.
    #[prop(default)]
    pub expected: Prop<SharedString>,
    /// The medicine.
    #[prop(default)]
    pub medicine: Prop<SharedString>,
    /// Check rows or cards.
    #[prop(default)]
    pub variant: Prop<DispenseVerifyVariant>,
}

/// The looks of [`DispenseVerify`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DispenseVerifyVariant {
    /// Check rows.
    #[default]
    List,
    /// Check cards.
    Card,
}

/// What a [`DispenseVerify`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DispenseVerifyEvent {
    /// The dispense was verified.
    Verify,
}

/// the last check before handing over a medicine: the pack's barcode typed or scanned and matched to the prescription on a lamp, the five rights ticked, and a key to verify once all agree.
#[component]
pub fn DispenseVerify(props: DispenseVerifyProps, cx: Scope<DispenseVerifyEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let code = signal(String::new());
            let ticks = signal(0usize);
            let hit = move || !code.with(|c| c.trim().is_empty()) && code.with(|c| c.trim() == props.expected.get().as_ref());
            panel().title(props.medicine).variant(PanelVariant::Ruled)
                .child(
                    text_field().label(copy::VE_SCAN()).placeholder(copy::VE_SCAN_HINT()).on_change(move |v: &String| code.set(v.clone()))
                )
                .child(
                    led_indicator().label(copy::VE_MATCH()).lit(Prop::bind(hit)).on(copy::VE_MATCHES()).off(copy::VE_NO_MATCH()).variant(LedIndicatorVariant::Signal)
                )
                .child(
                    checkbox_group().label(copy::VE_RIGHTS()).items(split(copy::VE_RIGHT_NAMES())).on_change(move |v: &Vec<String>| ticks.set(v.len()))
                        .variant(Prop::bind(move || match props.variant.get() { DispenseVerifyVariant::List => CheckboxGroupVariant::List, DispenseVerifyVariant::Card => CheckboxGroupVariant::Card }))
                )
                .child(
                    button().label(copy::VE_VERIFY()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || !hit() || ticks.get() < 5)).on_press(move || cx.emit(DispenseVerifyEvent::Verify))
                )
        })
    })
}
