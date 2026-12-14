//! 2245 InspectionForm: generated from compose; renders and answers its checks.

use ely_nsh_industry::{inspection_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(inspection_form().part("Bracket B-12").rows(vec![vec!["Length".into(), "120".into(), "0.2".into(), "120.1".into()]]).on_submit(move || said.set("submit".into())))))
}

#[test]
fn inspection_form_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/1/").unwrap(), "missing {}; on screen: {:?}", "text:/1/", app.screen().texts());
    app.press("text:SUBMIT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:submit").unwrap(), "missing {}; on screen: {:?}", "text:said:submit", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("IF_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3".into()), ("IF_EDIT".into(), "QV1S0 {cell}".into()), ("IF_INVALID".into(), "QV2S0".into()), ("IF_OK".into(), "QV3S0 {n} {total}".into()), ("IF_SUBMIT".into(), "QV4S0".into()), ("IF_TITLE".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(inspection_form().part("Bracket B-12").rows(vec![vec!["Length".into(), "120".into(), "0.2".into(), "120.1".into()]]).on_submit(move || said.set("submit".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(inspection_form().part("Bracket B-12").rows(vec![vec!["Length".into(), "120".into(), "0.2".into(), "120.1".into()]]).on_submit(move || said.set("submit".into())))))
}

#[test]
fn inspection_form_overrides_copy() {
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
