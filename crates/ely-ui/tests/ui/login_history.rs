//! 0580 LoginHistory: generated from compose; renders and answers its checks.

use ely_nsh_banking::{login_history};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(login_history().devices(vec!["IPHONE".into()]).events(vec!["SIGNED IN".into()]).times(vec!["09:12".into()]).on_secure(move || said.set("secure".into()))))
}

#[test]
fn login_history_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:09:12").unwrap(), "missing {}; on screen: {:?}", "text:09:12", app.screen().texts());
    app.press("text:SECURE ACCOUNT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:secure").unwrap(), "missing {}; on screen: {:?}", "text:said:secure", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LH_SECURE".into(), "QV0S0".into()), ("LH_TITLE".into(), "QV1S0".into()), ("LH_WORDS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3 | QV2S4 | QV2S5".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(login_history().devices(vec!["IPHONE".into()]).events(vec!["SIGNED IN".into()]).times(vec!["09:12".into()]).on_secure(move || said.set("secure".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(login_history().devices(vec!["IPHONE".into()]).events(vec!["SIGNED IN".into()]).times(vec!["09:12".into()]).on_secure(move || said.set("secure".into()))))
}

#[test]
fn login_history_overrides_copy() {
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
