//! 1437 DuplicateFinder: generated from compose; renders and answers its checks.

use ely_nsh_video::{duplicate_finder};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(duplicate_finder().rows(vec![vec!["A001.mov".into(), "2 GB".into(), "Day 1".into()], vec!["A001 copy.mov".into(), "2 GB".into(), "Exports".into()]]).depths(vec![0, 1]).on_resolve(move |k: &u32| said.set(format!("resolve {k}").into())))))
}

#[test]
fn duplicate_finder_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:REMOVE COPIES").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:resolve 1").unwrap(), "missing {}; on screen: {:?}", "text:said:resolve 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DF_ACTIONS".into(), "QV0S0".into()), ("DF_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("DF_COUNT".into(), "QV2S0 {n}".into()), ("DF_KEYS".into(), "QV3S0 | QV3S1".into()), ("DF_TABLE".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(duplicate_finder().rows(vec![vec!["A001.mov".into(), "2 GB".into(), "Day 1".into()], vec!["A001 copy.mov".into(), "2 GB".into(), "Exports".into()]]).depths(vec![0, 1]).on_resolve(move |k: &u32| said.set(format!("resolve {k}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(duplicate_finder().rows(vec![vec!["A001.mov".into(), "2 GB".into(), "Day 1".into()], vec!["A001 copy.mov".into(), "2 GB".into(), "Exports".into()]]).depths(vec![0, 1]).on_resolve(move |k: &u32| said.set(format!("resolve {k}").into())))))
}

#[test]
fn duplicate_finder_overrides_copy() {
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
