//! 1398 MarkerList: generated from compose; renders and answers its checks.

use ely_nsh_video::{marker_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(marker_list().markers(vec![vec!["00:00:04:12".into(), "Cue music".into(), "".into()]]).on_select(move |i: &u32| said.set(format!("marker {i}").into())))))
}

#[test]
fn marker_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/cue music/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:marker 0").unwrap(), "missing {}; on screen: {:?}", "text:said:marker 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("ML_COLOR".into(), "QV0S0".into()), ("ML_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("ML_EMPTY".into(), "QV2S0".into()), ("ML_SORT".into(), "QV3S0 {column}".into()), ("ML_SWATCHES".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3 | QV4S4 | QV4S5 | QV4S6 | QV4S7 | QV4S8 | QV4S9".into()), ("ML_TABLE".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(marker_list().markers(vec![vec!["00:00:04:12".into(), "Cue music".into(), "".into()]]).on_select(move |i: &u32| said.set(format!("marker {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(marker_list().markers(vec![vec!["00:00:04:12".into(), "Cue music".into(), "".into()]]).on_select(move |i: &u32| said.set(format!("marker {i}").into())))))
}

#[test]
fn marker_list_overrides_copy() {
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
