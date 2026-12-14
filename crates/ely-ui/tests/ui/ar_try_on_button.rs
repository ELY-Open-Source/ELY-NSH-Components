//! 0606 ArTryOnButton: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{ar_try_on_button};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(ar_try_on_button().product("CAP")))
}

#[test]
fn ar_try_on_button_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:VIEW IN ROOM").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:AR UNAVAILABLE").unwrap(), "missing {}; on screen: {:?}", "text:AR UNAVAILABLE", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AR_CAMERA".into(), "QV0S0 {product}".into()), ("AR_CLOSE".into(), "QV1S0".into()), ("AR_CONTROLS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3 | QV2S4 | QV2S5 | QV2S6".into()), ("AR_GRABBER".into(), "QV3S0".into()), ("AR_HOW".into(), "QV4S0".into()), ("AR_NONE".into(), "QV5S0".into()), ("AR_NONE_BODY".into(), "QV6S0".into()), ("AR_OPEN".into(), "QV7S0".into()), ("AR_TITLE".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(ar_try_on_button().product("CAP")))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(ar_try_on_button().product("CAP")))
}

#[test]
fn ar_try_on_button_overrides_copy() {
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
