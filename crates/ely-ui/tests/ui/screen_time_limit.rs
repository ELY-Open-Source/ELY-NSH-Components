//! 1948 ScreenTimeLimit: generated from compose; renders and answers its checks.

use ely_nsh_social::{screen_time_limit};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(screen_time_limit().today(30.0).limit(60.0).on_remind(move |v: &bool| said.set(format!("remind {v}").into())))))
}

#[test]
fn screen_time_limit_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Break reminder").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:remind false").unwrap(), "missing {}; on screen: {:?}", "text:said:remind false", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TL_DAYS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3 | QV0S4 | QV0S5 | QV0S6".into()), ("TL_LIMIT".into(), "QV1S0".into()), ("TL_OFF".into(), "QV2S0".into()), ("TL_ON".into(), "QV3S0".into()), ("TL_REMIND".into(), "QV4S0".into()), ("TL_REMIND_HINT".into(), "QV5S0".into()), ("TL_SERIES".into(), "QV6S0".into()), ("TL_SHARE".into(), "QV7S0 {value}".into()), ("TL_TODAY".into(), "QV8S0".into()), ("TL_UNIT".into(), "QV9S0".into()), ("TL_UNITS".into(), "QV10S0".into()), ("TL_WEEK".into(), "QV11S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_social::copy::register();
    ely_nsh_base::copy::set("social", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(screen_time_limit().today(30.0).limit(60.0).on_remind(move |v: &bool| said.set(format!("remind {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_social::copy::register(); ely_nsh_base::copy::set("social", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(screen_time_limit().today(30.0).limit(60.0).on_remind(move |v: &bool| said.set(format!("remind {v}").into())))))
}

#[test]
fn screen_time_limit_overrides_copy() {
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
