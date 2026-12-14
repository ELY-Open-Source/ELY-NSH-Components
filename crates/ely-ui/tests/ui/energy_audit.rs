//! 2385 EnergyAudit: generated from compose; renders and answers its checks.

use ely_nsh_energy::{energy_audit};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(energy_audit().fixes(vec!["Seal the attic".into()]).savings(vec!["$140 a year".into()]).on_book(move || said.set("book".into())))))
}

#[test]
fn energy_audit_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Seal the attic$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Seal the attic$/i", app.screen().texts());
    app.press("text:BOOK ASSESSMENT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:book").unwrap(), "missing {}; on screen: {:?}", "text:said:book", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("EA_AREAS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3 | QV0S4".into()), ("EA_BOOK".into(), "QV1S0".into()), ("EA_FIXES".into(), "QV2S0".into()), ("EA_NONE".into(), "QV3S0".into()), ("EA_SERIES".into(), "QV4S0 | QV4S1".into()), ("EA_TITLE".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(energy_audit().fixes(vec!["Seal the attic".into()]).savings(vec!["$140 a year".into()]).on_book(move || said.set("book".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(energy_audit().fixes(vec!["Seal the attic".into()]).savings(vec!["$140 a year".into()]).on_book(move || said.set("book".into())))))
}

#[test]
fn energy_audit_overrides_copy() {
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
