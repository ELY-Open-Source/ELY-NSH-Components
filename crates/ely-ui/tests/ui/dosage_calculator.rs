//! 0901 DosageCalculator: generated from compose; renders and answers its checks.

use ely_nsh_medical::{dosage_calculator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(dosage_calculator().drug("PARACETAMOL").max(1000.0)))
}

#[test]
fn dosage_calculator_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Calculated dose 300 mg").unwrap(), "missing {}; on screen: {:?}", "label:Calculated dose 300 mg", app.screen().texts());
    assert!(app.screen().matches("label:Volume to draw 12.5 mL").unwrap(), "missing {}; on screen: {:?}", "label:Volume to draw 12.5 mL", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DO_CONC".into(), "QV0S0".into()), ("DO_DOSE".into(), "QV1S0".into()), ("DO_KG".into(), "QV2S0".into()), ("DO_MG".into(), "QV3S0".into()), ("DO_MG_KG".into(), "QV4S0".into()), ("DO_MG_ML".into(), "QV5S0".into()), ("DO_ML".into(), "QV6S0".into()), ("DO_OVER".into(), "QV7S0".into()), ("DO_OVER_BODY".into(), "QV8S0 {max}".into()), ("DO_PER_KG".into(), "QV9S0".into()), ("DO_USE".into(), "QV10S0".into()), ("DO_VOLUME".into(), "QV11S0".into()), ("DO_WEIGHT".into(), "QV12S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(dosage_calculator().drug("PARACETAMOL").max(1000.0)))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(dosage_calculator().drug("PARACETAMOL").max(1000.0)))
}

#[test]
fn dosage_calculator_overrides_copy() {
    let pre_app = crate::start_bare::<PreCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    let pre = crate::screen_texts(&pre_app);
    let mut live = crate::start_bare::<LiveCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    let before = crate::screen_texts(&live);
    live.press_key("ctrl+shift+f12").unwrap();
    assert!(live.settle(), "the app never settled");
    let after = crate::screen_texts(&live);
    assert_eq!(after, pre, "live override diverged from pre-set mount");
    assert_ne!(after, before, "overriding copy did not change visible text");
    assert!(after.iter().any(|t| t.to_uppercase().contains("QV")), "missing override token on screen: {after:?}");
}
