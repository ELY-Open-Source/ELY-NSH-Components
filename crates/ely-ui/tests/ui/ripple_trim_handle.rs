//! 1393 RippleTrimHandle: generated from compose; renders and answers its checks.

use ely_nsh_video::{ripple_trim_handle};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(ripple_trim_handle().outgoing("Pier wide").incoming("Gull close").frames(-6.0).on_mode(move |i: &u32| said.set(format!("mode {i}").into())))))
}

#[test]
fn ripple_trim_handle_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Pier wide").unwrap(), "missing {}; on screen: {:?}", "text:Pier wide", app.screen().texts());
    app.press("text:SLIP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:mode 2").unwrap(), "missing {}; on screen: {:?}", "text:said:mode 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RT_FRAMES".into(), "QV0S0 {value}".into()), ("RT_HOLDS".into(), "QV1S0".into()), ("RT_MODE".into(), "QV2S0".into()), ("RT_MODES".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("RT_RIPPLE".into(), "QV4S0".into()), ("RT_SHIFTS".into(), "QV5S0".into()), ("RT_TRIM".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(ripple_trim_handle().outgoing("Pier wide").incoming("Gull close").frames(-6.0).on_mode(move |i: &u32| said.set(format!("mode {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(ripple_trim_handle().outgoing("Pier wide").incoming("Gull close").frames(-6.0).on_mode(move |i: &u32| said.set(format!("mode {i}").into())))))
}

#[test]
fn ripple_trim_handle_overrides_copy() {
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
