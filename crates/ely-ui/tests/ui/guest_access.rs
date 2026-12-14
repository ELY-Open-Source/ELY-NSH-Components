//! 1532 GuestAccess: generated from compose; renders and answers its checks.

use ely_nsh_home::{guest_access};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(guest_access().code("482913").until("2026-12-20").on_revoke(move || said.set("revoke".into())))))
}

#[test]
fn guest_access_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:REVOKE CODE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:revoke").unwrap(), "missing {}; on screen: {:?}", "text:said:revoke", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("GA_CODE".into(), "QV0S0".into()), ("GA_COPY".into(), "QV1S0".into()), ("GA_KEYS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into()), ("GA_MONTHS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3 | QV3S4 | QV3S5 | QV3S6 | QV3S7 | QV3S8 | QV3S9 | QV3S10 | QV3S11".into()), ("GA_REVOKE".into(), "QV4S0".into()), ("GA_UNTIL".into(), "QV5S0".into()), ("GA_WEEKDAYS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3 | QV6S4 | QV6S5 | QV6S6".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_home::copy::register();
    ely_nsh_base::copy::set("home", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(guest_access().code("482913").until("2026-12-20").on_revoke(move || said.set("revoke".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_home::copy::register(); ely_nsh_base::copy::set("home", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(guest_access().code("482913").until("2026-12-20").on_revoke(move || said.set("revoke".into())))))
}

#[test]
fn guest_access_overrides_copy() {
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
