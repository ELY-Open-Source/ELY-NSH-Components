//! 2505 CommunityReports: generated from compose; renders and answers its checks.

use ely_nsh_gov::{community_reports};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(community_reports().titles(vec!["Drug dealing at car park".into()]).previews(vec!["Seen again tonight".into()]).times(vec!["21:40".into()]).unread(vec![2]).marks(vec![1]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn community_reports_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Seen again tonight$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Seen again tonight$/i", app.screen().texts());
    app.press("text:/^Drug dealing at car park$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CQ_LIST".into(), "QV0S0".into()), ("CQ_TITLE".into(), "QV1S0".into()), ("CQ_UNREAD".into(), "QV2S0 {n}".into()), ("CQ_WORDS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3 {n} | QV3S4".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(community_reports().titles(vec!["Drug dealing at car park".into()]).previews(vec!["Seen again tonight".into()]).times(vec!["21:40".into()]).unread(vec![2]).marks(vec![1]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(community_reports().titles(vec!["Drug dealing at car park".into()]).previews(vec!["Seen again tonight".into()]).times(vec!["21:40".into()]).unread(vec![2]).marks(vec![1]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn community_reports_overrides_copy() {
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
