//! 1409 LutBrowser: generated from compose; renders and answers its checks.

use ely_nsh_video::{lut_browser};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(lut_browser().luts(vec!["Kodak 2383".into(), "Bleach bypass".into()]).sources(vec!["Film print".into(), "Look".into()]).on_apply(move |i: &u32| said.set(format!("lut {i}").into())))))
}

#[test]
fn lut_browser_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/bleach bypass/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:lut 1").unwrap(), "missing {}; on screen: {:?}", "text:said:lut 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LB_CLEAR".into(), "QV0S0".into()), ("LB_EMPTY".into(), "QV1S0".into()), ("LB_LIST".into(), "QV2S0".into()), ("LB_PERCENT".into(), "QV3S0 {value}".into()), ("LB_PLACEHOLDER".into(), "QV4S0".into()), ("LB_SEARCH".into(), "QV5S0".into()), ("LB_SIDES".into(), "QV6S0 | QV6S1 | QV6S2".into()), ("LB_STRENGTH".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(lut_browser().luts(vec!["Kodak 2383".into(), "Bleach bypass".into()]).sources(vec!["Film print".into(), "Look".into()]).on_apply(move |i: &u32| said.set(format!("lut {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(lut_browser().luts(vec!["Kodak 2383".into(), "Bleach bypass".into()]).sources(vec!["Film print".into(), "Look".into()]).on_apply(move |i: &u32| said.set(format!("lut {i}").into())))))
}

#[test]
fn lut_browser_overrides_copy() {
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
