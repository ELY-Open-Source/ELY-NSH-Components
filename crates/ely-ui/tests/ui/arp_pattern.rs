//! 1325 ArpPattern: generated from compose; renders and answers its checks.

use ely_nsh_audio::{arp_pattern};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(arp_pattern().modes(vec!["Up".into(), "Down".into(), "Up-down".into(), "Random".into()]).rates(vec!["1/8".into(), "1/16".into()]).values(vec![0.0, 1.0, 2.0, 0.5]))))
}

#[test]
fn arp_pattern_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/up-down/i").unwrap(), "missing {}; on screen: {:?}", "text:/up-down/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AR_HELD".into(), "QV0S0 {n}".into()), ("AR_KEYS".into(), "QV1S0".into()), ("AR_KEY_WORDS".into(), "QV2S0 {n} | QV2S1 | QV2S2 | QV2S3".into()), ("AR_PANEL".into(), "QV3S0".into()), ("AR_WORDS".into(), "QV4S0 | QV4S1 | QV4S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(arp_pattern().modes(vec!["Up".into(), "Down".into(), "Up-down".into(), "Random".into()]).rates(vec!["1/8".into(), "1/16".into()]).values(vec![0.0, 1.0, 2.0, 0.5]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(arp_pattern().modes(vec!["Up".into(), "Down".into(), "Up-down".into(), "Random".into()]).rates(vec!["1/8".into(), "1/16".into()]).values(vec![0.0, 1.0, 2.0, 0.5]))))
}

#[test]
fn arp_pattern_overrides_copy() {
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
