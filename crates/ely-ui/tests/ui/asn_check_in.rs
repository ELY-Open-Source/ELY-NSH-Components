//! 0725 AsnCheckIn: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{asn_check_in};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(asn_check_in().rows(vec![vec!["LP-1".into(), "LAMP".into(), "10".into(), "8".into()]]).on_confirm(move || said.set("confirm".into()))))
}

#[test]
fn asn_check_in_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:SHORTAGE DETECTED").unwrap(), "missing {}; on screen: {:?}", "text:SHORTAGE DETECTED", app.screen().texts());
    app.press("text:POST RECEIPT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:confirm").unwrap(), "missing {}; on screen: {:?}", "text:said:confirm", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AN_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3".into()), ("AN_CONFIRM".into(), "QV1S0".into()), ("AN_EDIT".into(), "QV2S0 {cell}".into()), ("AN_FORMAT".into(), "QV3S0 {value}".into()), ("AN_INVALID".into(), "QV4S0".into()), ("AN_LABEL".into(), "QV5S0".into()), ("AN_RECEIVED".into(), "QV6S0".into()), ("AN_SHORT".into(), "QV7S0".into()), ("AN_SHORT_BODY".into(), "QV8S0 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(asn_check_in().rows(vec![vec!["LP-1".into(), "LAMP".into(), "10".into(), "8".into()]]).on_confirm(move || said.set("confirm".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(asn_check_in().rows(vec![vec!["LP-1".into(), "LAMP".into(), "10".into(), "8".into()]]).on_confirm(move || said.set("confirm".into()))))
}

#[test]
fn asn_check_in_overrides_copy() {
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
