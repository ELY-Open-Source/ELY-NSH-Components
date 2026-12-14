//! 1661 RearEntertainment: generated from compose; renders and answers its checks.

use ely_nsh_car::{rear_entertainment};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(rear_entertainment().titles(vec!["Ocean".into()]).on_play(move |i: &u32| said.set(format!("play {i}").into())))))
}

#[test]
fn rear_entertainment_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PLAY NOW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:play 0").unwrap(), "missing {}; on screen: {:?}", "text:said:play 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RE_LABEL".into(), "QV0S0".into()), ("RE_MUTE".into(), "QV1S0".into()), ("RE_PLAY".into(), "QV2S0".into()), ("RE_UNMUTE".into(), "QV3S0".into()), ("RE_VOLUME".into(), "QV4S0".into()), ("RE_WORDS".into(), "QV5S0 | QV5S1 | QV5S2 {index} {count}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_car::copy::register();
    ely_nsh_base::copy::set("car", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(rear_entertainment().titles(vec!["Ocean".into()]).on_play(move |i: &u32| said.set(format!("play {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_car::copy::register(); ely_nsh_base::copy::set("car", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(rear_entertainment().titles(vec!["Ocean".into()]).on_play(move |i: &u32| said.set(format!("play {i}").into())))))
}

#[test]
fn rear_entertainment_overrides_copy() {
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
