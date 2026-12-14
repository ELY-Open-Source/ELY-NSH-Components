//! 2284 WaterTreatment: generated from compose; renders and answers its checks.

use ely_nsh_industry::{water_treatment};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(water_treatment().stage(2).readings(vec!["7.2".into(), "0.4 NTU".into(), "1.1 mg/L".into()]).ticks(vec!["06".into(), "07".into()]).turbidity(vec![0.5, 0.4]))))
}

#[test]
fn water_treatment_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:0.4 NTU").unwrap(), "missing {}; on screen: {:?}", "text:0.4 NTU", app.screen().texts());
    assert!(app.screen().matches("text:CHLORINE").unwrap(), "missing {}; on screen: {:?}", "text:CHLORINE", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("WR_DONE".into(), "QV0S0".into()), ("WR_NEXT".into(), "QV1S0".into()), ("WR_NOW".into(), "QV2S0".into()), ("WR_NTU".into(), "QV3S0".into()), ("WR_READINGS".into(), "QV4S0".into()), ("WR_SERIES".into(), "QV5S0".into()), ("WR_STAGES".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3 | QV6S4".into()), ("WR_STEP".into(), "QV7S0 {n} {total} {name} {state}".into()), ("WR_TERMS".into(), "QV8S0 | QV8S1 | QV8S2".into()), ("WR_TREND".into(), "QV9S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(water_treatment().stage(2).readings(vec!["7.2".into(), "0.4 NTU".into(), "1.1 mg/L".into()]).ticks(vec!["06".into(), "07".into()]).turbidity(vec![0.5, 0.4]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(water_treatment().stage(2).readings(vec!["7.2".into(), "0.4 NTU".into(), "1.1 mg/L".into()]).ticks(vec!["06".into(), "07".into()]).turbidity(vec![0.5, 0.4]))))
}

#[test]
fn water_treatment_overrides_copy() {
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
