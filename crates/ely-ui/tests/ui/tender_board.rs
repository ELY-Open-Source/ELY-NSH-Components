//! 0769 TenderBoard: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{tender_board};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(tender_board().rows(vec![vec!["LD-1".into(), "OSL-BGO".into(), "€820".into(), "DEC 12".into()], vec!["LD-2".into(), "OSL-TRD".into(), "€940".into(), "DEC 13".into()]]).on_decline(move |i: &u32| said.set(format!("decline {i}").into()))))
}

#[test]
fn tender_board_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:LD-2").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:DECLINE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:decline 1").unwrap(), "missing {}; on screen: {:?}", "text:said:decline 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TB_ACTIONS".into(), "QV0S0".into()), ("TB_ACTION_NAMES".into(), "QV1S0 | QV1S1".into()), ("TB_ANSWER".into(), "QV2S0".into()), ("TB_COLUMNS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("TB_EMPTY".into(), "QV4S0".into()), ("TB_EXPIRED".into(), "QV5S0".into()), ("TB_LABEL".into(), "QV6S0".into()), ("TB_UNITS".into(), "QV7S0 | QV7S1 | QV7S2 | QV7S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(tender_board().rows(vec![vec!["LD-1".into(), "OSL-BGO".into(), "€820".into(), "DEC 12".into()], vec!["LD-2".into(), "OSL-TRD".into(), "€940".into(), "DEC 13".into()]]).on_decline(move |i: &u32| said.set(format!("decline {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(tender_board().rows(vec![vec!["LD-1".into(), "OSL-BGO".into(), "€820".into(), "DEC 12".into()], vec!["LD-2".into(), "OSL-TRD".into(), "€940".into(), "DEC 13".into()]]).on_decline(move |i: &u32| said.set(format!("decline {i}").into()))))
}

#[test]
fn tender_board_overrides_copy() {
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
