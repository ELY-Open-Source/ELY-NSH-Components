//! 1688 SentryMode: generated from compose; renders and answers its checks.

use ely_nsh_car::{sentry_mode};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(sentry_mode().events(vec!["Person near door".into()]).times(vec!["02:14".into()]).on_change(move |v: &bool| said.set(format!("sentry {v}").into())))))
}

#[test]
fn sentry_mode_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/Sentry mode/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:sentry true").unwrap(), "missing {}; on screen: {:?}", "text:said:sentry true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SN_CAUGHT".into(), "QV0S0".into()), ("SN_IDLE".into(), "QV1S0".into()), ("SN_LABEL".into(), "QV2S0".into()), ("SN_LATEST".into(), "QV3S0".into()), ("SN_OFF".into(), "QV4S0".into()), ("SN_ON".into(), "QV5S0".into()), ("SN_REC".into(), "QV6S0".into()), ("SN_RECORDING".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_car::copy::register();
    ely_nsh_base::copy::set("car", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(sentry_mode().events(vec!["Person near door".into()]).times(vec!["02:14".into()]).on_change(move |v: &bool| said.set(format!("sentry {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_car::copy::register(); ely_nsh_base::copy::set("car", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(sentry_mode().events(vec!["Person near door".into()]).times(vec!["02:14".into()]).on_change(move |v: &bool| said.set(format!("sentry {v}").into())))))
}

#[test]
fn sentry_mode_overrides_copy() {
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
