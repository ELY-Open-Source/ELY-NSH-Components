//! 0671 ReferralInvite: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{referral_invite};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(referral_invite().code("ANA-7Q2").link("nord.example/r/ana").joined(4)))
}

#[test]
fn referral_invite_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:ANA-7Q2").unwrap(), "missing {}; on screen: {:?}", "text:ANA-7Q2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RI_CODE".into(), "QV0S0".into()), ("RI_COPY".into(), "QV1S0".into()), ("RI_JOINED".into(), "QV2S0".into()), ("RI_OFFER".into(), "QV3S0".into()), ("RI_SHARE".into(), "QV4S0".into()), ("RI_TARGETS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3 | QV5S4 | QV5S5".into()), ("RI_TITLE".into(), "QV6S0".into()), ("RI_WORDS".into(), "QV7S0 | QV7S1 | QV7S2 | QV7S3 | QV7S4 | QV7S5".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(referral_invite().code("ANA-7Q2").link("nord.example/r/ana").joined(4)))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(referral_invite().code("ANA-7Q2").link("nord.example/r/ana").joined(4)))
}

#[test]
fn referral_invite_overrides_copy() {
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
