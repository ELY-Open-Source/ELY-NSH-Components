//! 1291 ProjectBrowser: generated from compose; renders and answers its checks.

use ely_nsh_audio::{project_browser};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(project_browser().path(vec!["Projects".into()]).rows(vec![vec!["Night Drive".into(), "2048".into(), "May 2".into(), "Project".into()]]).details(vec![vec!["124".into(), "3:40".into(), "A minor".into()]]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn project_browser_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/A minor/").unwrap(), "missing {}; on screen: {:?}", "text:/A minor/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PJ_CLEAR".into(), "QV0S0".into()), ("PJ_DETAILS".into(), "QV1S0".into()), ("PJ_FILES".into(), "QV2S0".into()), ("PJ_SEARCH".into(), "QV3S0".into()), ("PJ_SEARCH_HINT".into(), "QV4S0".into()), ("PJ_TERMS".into(), "QV5S0 | QV5S1 | QV5S2".into()), ("PJ_WORDS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3 | QV6S4 | QV6S5 | QV6S6 | QV6S7 | QV6S8".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(project_browser().path(vec!["Projects".into()]).rows(vec![vec!["Night Drive".into(), "2048".into(), "May 2".into(), "Project".into()]]).details(vec![vec!["124".into(), "3:40".into(), "A minor".into()]]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(project_browser().path(vec!["Projects".into()]).rows(vec![vec!["Night Drive".into(), "2048".into(), "May 2".into(), "Project".into()]]).details(vec![vec!["124".into(), "3:40".into(), "A minor".into()]]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn project_browser_overrides_copy() {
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
