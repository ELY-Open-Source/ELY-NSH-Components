//! 1399 SourceMonitor: generated from compose; renders and answers its checks.

use ely_nsh_video::{source_monitor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(source_monitor().name("Pier wide").duration(20.0).points(vec![2.0, 8.0]).on_edit(move |k: &u32| said.set(format!("edit {k}").into())))))
}

#[test]
fn source_monitor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/pier wide/i").unwrap(), "missing {}; on screen: {:?}", "text:/pier wide/i", app.screen().texts());
    app.press("text:OVERWRITE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:edit 1").unwrap(), "missing {}; on screen: {:?}", "text:said:edit 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SM_EDITS".into(), "QV0S0".into()), ("SM_KEYS".into(), "QV1S0 | QV1S1".into()), ("SM_LIVE".into(), "QV2S0".into()), ("SM_LOADED".into(), "QV3S0".into()), ("SM_PAUSE".into(), "QV4S0".into()), ("SM_PAUSED".into(), "QV5S0".into()), ("SM_PLAY".into(), "QV6S0".into()), ("SM_RAIL".into(), "QV7S0".into()), ("SM_TIMECODE".into(), "QV8S0 {t}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(source_monitor().name("Pier wide").duration(20.0).points(vec![2.0, 8.0]).on_edit(move |k: &u32| said.set(format!("edit {k}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(source_monitor().name("Pier wide").duration(20.0).points(vec![2.0, 8.0]).on_edit(move |k: &u32| said.set(format!("edit {k}").into())))))
}

#[test]
fn source_monitor_overrides_copy() {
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
