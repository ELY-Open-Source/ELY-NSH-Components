//! 2257 FmeaTable: generated from compose; renders and answers its checks.

use ely_nsh_industry::{fmea_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(fmea_table().rows(vec![vec!["Seal leak".into(), "Fluid loss".into(), "8".into(), "3".into(), "4".into(), "=C1*D1*E1".into()]]))))
}

#[test]
fn fmea_table_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/96/").unwrap(), "missing {}; on screen: {:?}", "text:/96/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("FM_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3 | QV0S4 | QV0S5".into()), ("FM_TITLE".into(), "QV1S0".into()), ("FM_TOP".into(), "QV2S0 {mode} {n}".into()), ("FM_WORDS".into(), "QV3S0 | QV3S1 | QV3S2 {name} | QV3S3 | QV3S4".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(fmea_table().rows(vec![vec!["Seal leak".into(), "Fluid loss".into(), "8".into(), "3".into(), "4".into(), "=C1*D1*E1".into()]]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(fmea_table().rows(vec![vec!["Seal leak".into(), "Fluid loss".into(), "8".into(), "3".into(), "4".into(), "=C1*D1*E1".into()]]))))
}

#[test]
fn fmea_table_overrides_copy() {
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
