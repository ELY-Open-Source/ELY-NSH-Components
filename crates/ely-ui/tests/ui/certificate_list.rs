//! 1244 CertificateList: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{certificate_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(certificate_list().domains(vec!["acme.dev".into(), "shop.acme.dev".into()]).issuers(vec!["LE".into(), "LE".into()]).expiries(vec!["1 Mar".into(), "20 Dec".into()]).days(vec![80, 10]).on_renew(move |i: &u32| said.set(format!("renew {i}").into())))))
}

#[test]
fn certificate_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RENEW NOW >> nth=1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:renew 1").unwrap(), "missing {}; on screen: {:?}", "text:said:renew 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CE_DISMISS".into(), "QV0S0".into()), ("CE_LEFT".into(), "QV1S0 {n}".into()), ("CE_LINE".into(), "QV2S0 {issuer} {date}".into()), ("CE_RENEW".into(), "QV3S0".into()), ("CE_SOON".into(), "QV4S0 {n}".into()), ("CE_SOON_BODY".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(certificate_list().domains(vec!["acme.dev".into(), "shop.acme.dev".into()]).issuers(vec!["LE".into(), "LE".into()]).expiries(vec!["1 Mar".into(), "20 Dec".into()]).days(vec![80, 10]).on_renew(move |i: &u32| said.set(format!("renew {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(certificate_list().domains(vec!["acme.dev".into(), "shop.acme.dev".into()]).issuers(vec!["LE".into(), "LE".into()]).expiries(vec!["1 Mar".into(), "20 Dec".into()]).days(vec![80, 10]).on_renew(move |i: &u32| said.set(format!("renew {i}").into())))))
}

#[test]
fn certificate_list_overrides_copy() {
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
