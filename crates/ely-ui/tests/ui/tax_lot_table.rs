//! 0411 TaxLotTable: generated from compose; renders and answers its checks.

use ely_nsh_finance::{tax_lot_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(tax_lot_table().lots(vec![vec!["2021-03-04".into(), "10".into(), "1200".into(), "1893".into(), "693".into(), "LONG".into()]]).gains(vec![693.0])
    .on_pick(move |p: &Vec<u32>| said.set(format!("pick {}", p.len()).into()))))
}

#[test]
fn tax_lot_table_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:2021-03-04").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pick 1").unwrap(), "missing {}; on screen: {:?}", "text:said:pick 1", app.screen().texts());
    assert!(app.screen().matches("text:693").unwrap(), "missing {}; on screen: {:?}", "text:693", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TL_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3 | QV0S4 | QV0S5".into()), ("TL_EMPTY".into(), "QV1S0".into()), ("TL_GAIN".into(), "QV2S0".into()), ("TL_PICKED".into(), "QV3S0 {n}".into()), ("TL_TITLE".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(tax_lot_table().lots(vec![vec!["2021-03-04".into(), "10".into(), "1200".into(), "1893".into(), "693".into(), "LONG".into()]]).gains(vec![693.0])
    .on_pick(move |p: &Vec<u32>| said.set(format!("pick {}", p.len()).into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(tax_lot_table().lots(vec![vec!["2021-03-04".into(), "10".into(), "1200".into(), "1893".into(), "693".into(), "LONG".into()]]).gains(vec![693.0])
    .on_pick(move |p: &Vec<u32>| said.set(format!("pick {}", p.len()).into()))))
}

#[test]
fn tax_lot_table_overrides_copy() {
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
