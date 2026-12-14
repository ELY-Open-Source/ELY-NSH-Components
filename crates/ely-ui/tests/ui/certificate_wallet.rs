//! 2422 CertificateWallet: generated from compose; renders and answers its checks.

use ely_nsh_gov::{certificate_wallet};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(certificate_wallet().titles(vec!["Driving licence".into()]).issuers(vec!["Traffic Police".into()]).expires(vec!["2031-05-01".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn certificate_wallet_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Driving licence$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Driving licence$/i", app.screen().texts());
    app.press("text:/^Driving licence$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CW_CLEAR".into(), "QV0S0".into()), ("CW_FIND".into(), "QV1S0".into()), ("CW_FIND_HINT".into(), "QV2S0".into()), ("CW_META".into(), "QV3S0 {issuer} {date}".into()), ("CW_NONE".into(), "QV4S0".into()), ("CW_TITLE".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(certificate_wallet().titles(vec!["Driving licence".into()]).issuers(vec!["Traffic Police".into()]).expires(vec!["2031-05-01".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(certificate_wallet().titles(vec!["Driving licence".into()]).issuers(vec!["Traffic Police".into()]).expires(vec!["2031-05-01".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn certificate_wallet_overrides_copy() {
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
