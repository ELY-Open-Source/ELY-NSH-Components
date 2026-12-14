//! 2581 DataSourceSync: generated from compose; renders and answers its checks.

use ely_nsh_ai::{data_source_sync};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(data_source_sync().sources(vec!["Drive".into(), "Notion".into()]).last(vec!["5 min ago".into(), "1 h ago".into()]).states(vec![0, 2]).on_sync(move |i: &u32| said.set(format!("sync {i}").into())))))
}

#[test]
fn data_source_sync_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^1 h ago$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^1 h ago$/i", app.screen().texts());
    app.press("text:SYNC NOW >> nth=1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:sync 1").unwrap(), "missing {}; on screen: {:?}", "text:said:sync 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DS_CHECKED".into(), "QV0S0 {item}".into()), ("DS_SCHEDULE".into(), "QV1S0".into()), ("DS_SCHEDULES".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into()), ("DS_STATES".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("DS_SYNC".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(data_source_sync().sources(vec!["Drive".into(), "Notion".into()]).last(vec!["5 min ago".into(), "1 h ago".into()]).states(vec![0, 2]).on_sync(move |i: &u32| said.set(format!("sync {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(data_source_sync().sources(vec!["Drive".into(), "Notion".into()]).last(vec!["5 min ago".into(), "1 h ago".into()]).states(vec![0, 2]).on_sync(move |i: &u32| said.set(format!("sync {i}").into())))))
}

#[test]
fn data_source_sync_overrides_copy() {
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
