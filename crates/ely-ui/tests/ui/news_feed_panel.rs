//! 0426 NewsFeedPanel: generated from compose; renders and answers its checks.

use ely_nsh_finance::{news_feed_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(news_feed_panel().sources(vec!["WIRE".into()]).headlines(vec!["Chipmaker beats".into()]).times(vec!["2M".into()]).on_scope(move |i: &u32| said.set(format!("scope {i}").into()))))
}

#[test]
fn news_feed_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Chipmaker beats").unwrap(), "missing {}; on screen: {:?}", "text:Chipmaker beats", app.screen().texts());
    app.press("text:COMPANY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:scope 1").unwrap(), "missing {}; on screen: {:?}", "text:said:scope 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("NF_FRESH".into(), "QV0S0 {n}".into()), ("NF_MORE".into(), "QV1S0".into()), ("NF_SCOPE".into(), "QV2S0".into()), ("NF_SCOPES".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("NF_TITLE".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(news_feed_panel().sources(vec!["WIRE".into()]).headlines(vec!["Chipmaker beats".into()]).times(vec!["2M".into()]).on_scope(move |i: &u32| said.set(format!("scope {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(news_feed_panel().sources(vec!["WIRE".into()]).headlines(vec!["Chipmaker beats".into()]).times(vec!["2M".into()]).on_scope(move |i: &u32| said.set(format!("scope {i}").into()))))
}

#[test]
fn news_feed_panel_overrides_copy() {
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
