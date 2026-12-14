//! 0719 HazmatDeclaration: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{hazmat_declaration};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(hazmat_declaration().value("1266")))
}

#[test]
fn hazmat_declaration_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:No dangerous goods declared for this shipment.").unwrap(), "missing {}; on screen: {:?}", "text:No dangerous goods declared for this shipment.", app.screen().texts());
    app.press("label:Contains hazmat").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:No dangerous goods declared for this shipment.").unwrap(), "still shows {}; on screen: {:?}", "text:No dangerous goods declared for this shipment.", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("HZ_CHECKED".into(), "QV0S0 {item}".into()), ("HZ_CHECKS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("HZ_CLASS".into(), "QV2S0".into()), ("HZ_CLASSES".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3 | QV3S4 | QV3S5 | QV3S6 | QV3S7 | QV3S8".into()), ("HZ_DECLARE".into(), "QV4S0".into()), ("HZ_HOLDS".into(), "QV5S0".into()), ("HZ_HOLDS_HINT".into(), "QV6S0".into()), ("HZ_MASK".into(), "QV7S0".into()), ("HZ_NONE".into(), "QV8S0".into()), ("HZ_OFF".into(), "QV9S0".into()), ("HZ_ON".into(), "QV10S0".into()), ("HZ_PACKING".into(), "QV11S0".into()), ("HZ_PICK".into(), "QV12S0".into()), ("HZ_QTY".into(), "QV13S0".into()), ("HZ_TITLE".into(), "QV14S0".into()), ("HZ_UN".into(), "QV15S0".into()), ("HZ_UNITS".into(), "QV16S0 | QV16S1".into()), ("HZ_UN_HINT".into(), "QV17S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(hazmat_declaration().value("1266")))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(hazmat_declaration().value("1266")))
}

#[test]
fn hazmat_declaration_overrides_copy() {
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
