//! 2231 BomViewer: generated from compose; renders and answers its checks.

use ely_nsh_industry::{bom_viewer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(bom_viewer().product("Pump PX-40").revision("Rev C").rows(vec![vec!["Housing".into(), "1".into(), "ea".into()]]).depths(vec![0]))))
}

#[test]
fn bom_viewer_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Housing$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Housing$/i", app.screen().texts());
    assert!(app.screen().matches("text:/Rev C/i").unwrap(), "missing {}; on screen: {:?}", "text:/Rev C/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("BV_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("BV_LINES".into(), "QV1S0 {n}".into()), ("BV_TITLE".into(), "QV2S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(bom_viewer().product("Pump PX-40").revision("Rev C").rows(vec![vec!["Housing".into(), "1".into(), "ea".into()]]).depths(vec![0]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(bom_viewer().product("Pump PX-40").revision("Rev C").rows(vec![vec!["Housing".into(), "1".into(), "ea".into()]]).depths(vec![0]))))
}

#[test]
fn bom_viewer_overrides_copy() {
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
