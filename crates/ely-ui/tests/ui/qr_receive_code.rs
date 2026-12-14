//! 0505 QrReceiveCode: generated from compose; renders and answers its checks.

use ely_nsh_banking::{qr_receive_code};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(qr_receive_code().account("pay://acct/42").name("ANA").on_share(move |l: &String| said.set(format!("share {l}").into()))))
}

#[test]
fn qr_receive_code_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SHARE CODE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:share pay://acct/42").unwrap(), "missing {}; on screen: {:?}", "text:said:share pay://acct/42", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("QR_AMOUNT".into(), "QV0S0".into()), ("QR_AMOUNT_HINT".into(), "QV1S0".into()), ("QR_CODE".into(), "QV2S0".into()), ("QR_COPY".into(), "QV3S0".into()), ("QR_SHARE".into(), "QV4S0".into()), ("QR_TITLE".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(qr_receive_code().account("pay://acct/42").name("ANA").on_share(move |l: &String| said.set(format!("share {l}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(qr_receive_code().account("pay://acct/42").name("ANA").on_share(move |l: &String| said.set(format!("share {l}").into()))))
}

#[test]
fn qr_receive_code_overrides_copy() {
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
