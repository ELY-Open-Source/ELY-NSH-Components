//! 2234 Traceability: generated from compose; renders and answers its checks.

use ely_nsh_industry::{traceability};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(traceability().serial("SN-0042").steps(vec!["Cut".into()]).times(vec!["08:02".into()]).materials(vec!["Steel coil".into()]).lots(vec!["L-7781".into()]).on_search(move |v: &String| said.set(format!("find {v}").into())))))
}

#[test]
fn traceability_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^L\\-7781$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^L\\-7781$/i", app.screen().texts());
    assert!(app.screen().matches("text:/^Steel coil$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Steel coil$/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TC_CLEAR".into(), "QV0S0".into()), ("TC_HINT".into(), "QV1S0".into()), ("TC_LAST".into(), "QV2S0".into()), ("TC_LOTS".into(), "QV3S0".into()), ("TC_ROUTE".into(), "QV4S0".into()), ("TC_SEARCH".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(traceability().serial("SN-0042").steps(vec!["Cut".into()]).times(vec!["08:02".into()]).materials(vec!["Steel coil".into()]).lots(vec!["L-7781".into()]).on_search(move |v: &String| said.set(format!("find {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(traceability().serial("SN-0042").steps(vec!["Cut".into()]).times(vec!["08:02".into()]).materials(vec!["Steel coil".into()]).lots(vec!["L-7781".into()]).on_search(move |v: &String| said.set(format!("find {v}").into())))))
}

#[test]
fn traceability_overrides_copy() {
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
