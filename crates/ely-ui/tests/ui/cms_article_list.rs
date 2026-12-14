//! 2052 CmsArticleList: generated from compose; renders and answers its checks.

use ely_nsh_media::{cms_article_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(cms_article_list().pages(3).on_filter(move |i: &u32| said.set(format!("state {i}").into())))))
}

#[test]
fn cms_article_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:REVIEW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:state 2").unwrap(), "missing {}; on screen: {:?}", "text:said:state 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("KA_CLEAR".into(), "QV0S0".into()), ("KA_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3 | QV1S4".into()), ("KA_EMPTY".into(), "QV2S0".into()), ("KA_LABEL".into(), "QV3S0".into()), ("KA_MORE".into(), "QV4S0".into()), ("KA_NEXT".into(), "QV5S0".into()), ("KA_PAGE".into(), "QV6S0 {n}".into()), ("KA_PAGES".into(), "QV7S0".into()), ("KA_PREVIOUS".into(), "QV8S0".into()), ("KA_SEARCH".into(), "QV9S0".into()), ("KA_SEARCH_HINT".into(), "QV10S0".into()), ("KA_SORT".into(), "QV11S0 {column}".into()), ("KA_STATE".into(), "QV12S0".into()), ("KA_STATES".into(), "QV13S0 | QV13S1 | QV13S2 | QV13S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_media::copy::register();
    ely_nsh_base::copy::set("media", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(cms_article_list().pages(3).on_filter(move |i: &u32| said.set(format!("state {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_media::copy::register(); ely_nsh_base::copy::set("media", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(cms_article_list().pages(3).on_filter(move |i: &u32| said.set(format!("state {i}").into())))))
}

#[test]
fn cms_article_list_overrides_copy() {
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
