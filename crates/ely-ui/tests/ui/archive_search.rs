//! 2068 ArchiveSearch: generated from compose; renders and answers its checks.

use ely_nsh_media::{archive_search};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(archive_search().hits(vec!["Dam opens".into(), "Dam shut".into()]).on_open(move |i: &u32| said.set(format!("hit {i}").into())))))
}

#[test]
fn archive_search_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:DAM SHUT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:hit 1").unwrap(), "missing {}; on screen: {:?}", "text:said:hit 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AS_CLEAR".into(), "QV0S0".into()), ("AS_EMPTY".into(), "QV1S0".into()), ("AS_FILTERS".into(), "QV2S0".into()), ("AS_FILTER_NAMES".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("AS_FOUND".into(), "QV4S0 {n}".into()), ("AS_KEYS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3".into()), ("AS_MONTHS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3 | QV6S4 | QV6S5 | QV6S6 | QV6S7 | QV6S8 | QV6S9 | QV6S10 | QV6S11".into()), ("AS_RESULTS".into(), "QV7S0".into()), ("AS_SEARCH".into(), "QV8S0".into()), ("AS_SEARCH_HINT".into(), "QV9S0".into()), ("AS_SPAN".into(), "QV10S0".into()), ("AS_WEEKDAYS".into(), "QV11S0 | QV11S1 | QV11S2 | QV11S3 | QV11S4 | QV11S5 | QV11S6".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_media::copy::register();
    ely_nsh_base::copy::set("media", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(archive_search().hits(vec!["Dam opens".into(), "Dam shut".into()]).on_open(move |i: &u32| said.set(format!("hit {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_media::copy::register(); ely_nsh_base::copy::set("media", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(archive_search().hits(vec!["Dam opens".into(), "Dam shut".into()]).on_open(move |i: &u32| said.set(format!("hit {i}").into())))))
}

#[test]
fn archive_search_overrides_copy() {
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
