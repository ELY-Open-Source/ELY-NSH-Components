//! 2248 CapaTracker: generated from compose; renders and answers its checks.

use ely_nsh_industry::{capa_tracker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(capa_tracker().rows(vec![vec!["CAPA-88".into(), "Burr on edge".into(), "M. Chen".into(), "Apr 30".into()]]).counts(vec!["4".into(), "1".into(), "12".into()]).on_view(move |i: &u32| said.set(format!("view {i}").into())))))
}

#[test]
fn capa_tracker_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Burr on edge").unwrap(), "missing {}; on screen: {:?}", "text:Burr on edge", app.screen().texts());
    app.press("text:/OVERDUE/").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:view 1").unwrap(), "missing {}; on screen: {:?}", "text:said:view 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CA_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3".into()), ("CA_EMPTY".into(), "QV1S0".into()), ("CA_SORT".into(), "QV2S0 {column}".into()), ("CA_TITLE".into(), "QV3S0".into()), ("CA_VIEWS".into(), "QV4S0".into()), ("CA_VIEW_NAMES".into(), "QV5S0 | QV5S1 | QV5S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(capa_tracker().rows(vec![vec!["CAPA-88".into(), "Burr on edge".into(), "M. Chen".into(), "Apr 30".into()]]).counts(vec!["4".into(), "1".into(), "12".into()]).on_view(move |i: &u32| said.set(format!("view {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(capa_tracker().rows(vec![vec!["CAPA-88".into(), "Burr on edge".into(), "M. Chen".into(), "Apr 30".into()]]).counts(vec!["4".into(), "1".into(), "12".into()]).on_view(move |i: &u32| said.set(format!("view {i}").into())))))
}

#[test]
fn capa_tracker_overrides_copy() {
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
