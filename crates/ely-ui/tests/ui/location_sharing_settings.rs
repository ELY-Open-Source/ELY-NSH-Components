//! 1952 LocationSharingSettings: generated from compose; renders and answers its checks.

use ely_nsh_social::{location_sharing_settings};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(location_sharing_settings().people(vec!["Theo".into()]).until(vec!["18:00".into()]).on_stop(move |i: &u32| said.set(format!("stop {i}").into())))))
}

#[test]
fn location_sharing_settings_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:STOP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:stop 0").unwrap(), "missing {}; on screen: {:?}", "text:said:stop 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LS_LIVE".into(), "QV0S0".into()), ("LS_MODE".into(), "QV1S0".into()), ("LS_MODES".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("LS_MODE_HINTS".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("LS_NOBODY".into(), "QV4S0".into()), ("LS_OFF".into(), "QV5S0".into()), ("LS_ON".into(), "QV6S0".into()), ("LS_PRECISE".into(), "QV7S0".into()), ("LS_PRECISE_HINT".into(), "QV8S0".into()), ("LS_STOP".into(), "QV9S0".into()), ("LS_UNTIL".into(), "QV10S0 {time}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_social::copy::register();
    ely_nsh_base::copy::set("social", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(location_sharing_settings().people(vec!["Theo".into()]).until(vec!["18:00".into()]).on_stop(move |i: &u32| said.set(format!("stop {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_social::copy::register(); ely_nsh_base::copy::set("social", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(location_sharing_settings().people(vec!["Theo".into()]).until(vec!["18:00".into()]).on_stop(move |i: &u32| said.set(format!("stop {i}").into())))))
}

#[test]
fn location_sharing_settings_overrides_copy() {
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
