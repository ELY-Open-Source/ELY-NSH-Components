//! 2210 SparePartsInventory: generated from compose; renders and answers its checks.

use ely_nsh_industry::{spare_parts_inventory};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(spare_parts_inventory().rows(vec![vec!["Seal kit".into(), "B-12".into(), "1".into(), "4".into()]]).low(vec![0]).on_reorder(move |i: &u32| said.set(format!("reorder {i}").into())))))
}

#[test]
fn spare_parts_inventory_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:Seal kit").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:Highlighted parts are below minimum stock level.").unwrap(), "missing {}; on screen: {:?}", "text:Highlighted parts are below minimum stock level.", app.screen().texts());
    app.press("text:REORDER LOW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:reorder 0").unwrap(), "missing {}; on screen: {:?}", "text:said:reorder 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SP_BELOW".into(), "QV0S0".into()), ("SP_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("SP_EMPTY".into(), "QV2S0".into()), ("SP_LOW".into(), "QV3S0".into()), ("SP_REORDER".into(), "QV4S0".into()), ("SP_SORT".into(), "QV5S0 {column}".into()), ("SP_TITLE".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(spare_parts_inventory().rows(vec![vec!["Seal kit".into(), "B-12".into(), "1".into(), "4".into()]]).low(vec![0]).on_reorder(move |i: &u32| said.set(format!("reorder {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(spare_parts_inventory().rows(vec![vec!["Seal kit".into(), "B-12".into(), "1".into(), "4".into()]]).low(vec![0]).on_reorder(move |i: &u32| said.set(format!("reorder {i}").into())))))
}

#[test]
fn spare_parts_inventory_overrides_copy() {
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
