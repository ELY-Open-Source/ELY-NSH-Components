//! 2198 PlcTagTable: generated from compose; renders and answers its checks.

use ely_nsh_industry::{plc_tag_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(plc_tag_table().rows(vec![vec!["Pump_Run".into(), "DB10.DBX0.0".into(), "1".into(), "Good".into()]]))))
}

#[test]
fn plc_tag_table_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Pump_Run$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Pump_Run$/i", app.screen().texts());
    assert!(app.screen().matches("text:ADDRESS").unwrap(), "missing {}; on screen: {:?}", "text:ADDRESS", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PT_CLEAR".into(), "QV0S0".into()), ("PT_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("PT_EDIT".into(), "QV2S0 {cell}".into()), ("PT_HINT".into(), "QV3S0".into()), ("PT_INVALID".into(), "QV4S0".into()), ("PT_SEARCH".into(), "QV5S0".into()), ("PT_TITLE".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(plc_tag_table().rows(vec![vec!["Pump_Run".into(), "DB10.DBX0.0".into(), "1".into(), "Good".into()]]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(plc_tag_table().rows(vec![vec!["Pump_Run".into(), "DB10.DBX0.0".into(), "1".into(), "Good".into()]]))))
}

#[test]
fn plc_tag_table_overrides_copy() {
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
