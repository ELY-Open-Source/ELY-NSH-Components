//! 2224 WorkOrderBoard: generated from compose; renders and answers its checks.

use ely_nsh_industry::{work_order_board};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(work_order_board().cards(vec!["WO-881 Brackets".into()]).lanes(vec![0]))))
}

#[test]
fn work_order_board_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/WO-881/").unwrap(), "missing {}; on screen: {:?}", "text:/WO-881/", app.screen().texts());
    assert!(app.screen().matches("text:RELEASED").unwrap(), "missing {}; on screen: {:?}", "text:RELEASED", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("WB_ADD".into(), "QV0S0".into()), ("WB_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("WB_EMPTY".into(), "QV2S0".into()), ("WB_SHIFT".into(), "QV3S0 {card} {column}".into()), ("WB_TITLE".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(work_order_board().cards(vec!["WO-881 Brackets".into()]).lanes(vec![0]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(work_order_board().cards(vec!["WO-881 Brackets".into()]).lanes(vec![0]))))
}

#[test]
fn work_order_board_overrides_copy() {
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
