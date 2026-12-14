//! 1418 LowerThird: generated from compose; renders and answers its checks.

use ely_nsh_video::{lower_third};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(lower_third().name("Ines Okafor").role("Harbour master").seconds(5.0).on_entry(move |i: &u32| said.set(format!("entry {i}").into())))))
}

#[test]
fn lower_third_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/ines okafor/i").unwrap(), "missing {}; on screen: {:?}", "text:/ines okafor/i", app.screen().texts());
    app.press("text:WIPE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:entry 1").unwrap(), "missing {}; on screen: {:?}", "text:said:entry 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LT_ENTRIES".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("LT_ENTRY".into(), "QV1S0".into()), ("LT_HOLD".into(), "QV2S0".into()), ("LT_PREVIEW".into(), "QV3S0".into()), ("LT_SECONDS".into(), "QV4S0 {value}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(lower_third().name("Ines Okafor").role("Harbour master").seconds(5.0).on_entry(move |i: &u32| said.set(format!("entry {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(lower_third().name("Ines Okafor").role("Harbour master").seconds(5.0).on_entry(move |i: &u32| said.set(format!("entry {i}").into())))))
}

#[test]
fn lower_third_overrides_copy() {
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
