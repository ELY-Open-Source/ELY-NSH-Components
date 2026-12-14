//! 2435 PopulationHeatmap: generated from compose; renders and answers its checks.

use ely_nsh_gov::{population_heatmap};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(population_heatmap().districts(vec!["Old Town".into()]).hours(vec!["08".into(), "12".into()]).values(vec![vec![12.0, 30.0]]).on_day(move |i: &u32| said.set(format!("day {i}").into())))))
}

#[test]
fn population_heatmap_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Old Town$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Old Town$/i", app.screen().texts());
    app.press("text:WEEKEND").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:day 1").unwrap(), "missing {}; on screen: {:?}", "text:said:day 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PH_DAY".into(), "QV0S0".into()), ("PH_DAYS".into(), "QV1S0 | QV1S1".into()), ("PH_LEGEND".into(), "QV2S0 | QV2S1".into()), ("PH_MAP".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(population_heatmap().districts(vec!["Old Town".into()]).hours(vec!["08".into(), "12".into()]).values(vec![vec![12.0, 30.0]]).on_day(move |i: &u32| said.set(format!("day {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(population_heatmap().districts(vec!["Old Town".into()]).hours(vec!["08".into(), "12".into()]).values(vec![vec![12.0, 30.0]]).on_day(move |i: &u32| said.set(format!("day {i}").into())))))
}

#[test]
fn population_heatmap_overrides_copy() {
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
