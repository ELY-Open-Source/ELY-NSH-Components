//! 2048 TrialOffer: generated from compose; renders and answers its checks.

use ely_nsh_media::{trial_offer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(trial_offer().days(14).price("$5").on_start(move || said.set("start".into())))))
}

#[test]
fn trial_offer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:START TRIAL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:start").unwrap(), "missing {}; on screen: {:?}", "text:said:start", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TO_ENDS".into(), "QV0S0".into()), ("TO_OVER".into(), "QV1S0".into()), ("TO_START".into(), "QV2S0".into()), ("TO_TERMS".into(), "QV3S0".into()), ("TO_THEN".into(), "QV4S0 {price}".into()), ("TO_TITLE".into(), "QV5S0 {n}".into()), ("TO_UNITS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_media::copy::register();
    ely_nsh_base::copy::set("media", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(trial_offer().days(14).price("$5").on_start(move || said.set("start".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_media::copy::register(); ely_nsh_base::copy::set("media", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(trial_offer().days(14).price("$5").on_start(move || said.set("start".into())))))
}

#[test]
fn trial_offer_overrides_copy() {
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
