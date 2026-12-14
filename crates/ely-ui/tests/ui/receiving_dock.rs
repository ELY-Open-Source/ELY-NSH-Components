//! 0724 ReceivingDock: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{receiving_dock};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(receiving_dock().doors(vec!["D1".into(), "D2".into()]).busy(vec![0]).rows(vec![vec!["TRK-88".into(), "NORDPOST".into(), "10:30".into(), "ON SITE".into()]]).on_assign(move |i: &u32| said.set(format!("assign {i}").into()))))
}

#[test]
fn receiving_dock_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:TRK-88").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:ASSIGN DOOR").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:assign 0").unwrap(), "missing {}; on screen: {:?}", "text:said:assign 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RD_ASSIGN".into(), "QV0S0".into()), ("RD_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("RD_DUE".into(), "QV2S0".into()), ("RD_EMPTY".into(), "QV3S0".into()), ("RD_FREE".into(), "QV4S0".into()), ("RD_TAKEN".into(), "QV5S0".into()), ("RD_TITLE".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(receiving_dock().doors(vec!["D1".into(), "D2".into()]).busy(vec![0]).rows(vec![vec!["TRK-88".into(), "NORDPOST".into(), "10:30".into(), "ON SITE".into()]]).on_assign(move |i: &u32| said.set(format!("assign {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(receiving_dock().doors(vec!["D1".into(), "D2".into()]).busy(vec![0]).rows(vec![vec!["TRK-88".into(), "NORDPOST".into(), "10:30".into(), "ON SITE".into()]]).on_assign(move |i: &u32| said.set(format!("assign {i}").into()))))
}

#[test]
fn receiving_dock_overrides_copy() {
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
