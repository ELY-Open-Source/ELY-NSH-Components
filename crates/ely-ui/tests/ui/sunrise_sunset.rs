//! 1582 SunriseSunset: generated from compose; renders and answers its checks.

use ely_nsh_home::{sunrise_sunset};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(sunrise_sunset().times(vec!["07:58".into(), "15:52".into()]).on_sun(move |i: &u32| said.set(format!("sun {i}").into())))))
}

#[test]
fn sunrise_sunset_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SUNSET").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:sun 1").unwrap(), "missing {}; on screen: {:?}", "text:said:sun 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SS_HINT".into(), "QV0S0".into()), ("SS_LABEL".into(), "QV1S0".into()), ("SS_MINUTES".into(), "QV2S0 {value}".into()), ("SS_MOMENTS".into(), "QV3S0 | QV3S1".into()), ("SS_OFFSET".into(), "QV4S0".into()), ("SS_TODAY".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_home::copy::register();
    ely_nsh_base::copy::set("home", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(sunrise_sunset().times(vec!["07:58".into(), "15:52".into()]).on_sun(move |i: &u32| said.set(format!("sun {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_home::copy::register(); ely_nsh_base::copy::set("home", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(sunrise_sunset().times(vec!["07:58".into(), "15:52".into()]).on_sun(move |i: &u32| said.set(format!("sun {i}").into())))))
}

#[test]
fn sunrise_sunset_overrides_copy() {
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
