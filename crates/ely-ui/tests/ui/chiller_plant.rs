//! 2282 ChillerPlant: generated from compose; renders and answers its checks.

use ely_nsh_industry::{chiller_plant};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(chiller_plant().supply("6.7").back("12.2").efficiency(0.62).chillers(vec!["CH-1".into()]).states(vec!["On, 78%".into()]).on_stage(move |i: &u32| said.set(format!("stage {i}").into())))))
}

#[test]
fn chiller_plant_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Chilled supply 6\\.7/").unwrap(), "missing {}; on screen: {:?}", "label:/Chilled supply 6\\.7/", app.screen().texts());
    app.press("text:CH-1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:stage 0").unwrap(), "missing {}; on screen: {:?}", "text:said:stage 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CH_CHILLERS".into(), "QV0S0".into()), ("CH_DEG".into(), "QV1S0".into()), ("CH_EFFICIENCY".into(), "QV2S0".into()), ("CH_EMPTY".into(), "QV3S0".into()), ("CH_MARKS".into(), "QV4S0 | QV4S1".into()), ("CH_RETURN".into(), "QV5S0".into()), ("CH_SUPPLY".into(), "QV6S0".into()), ("CH_UNIT".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(chiller_plant().supply("6.7").back("12.2").efficiency(0.62).chillers(vec!["CH-1".into()]).states(vec!["On, 78%".into()]).on_stage(move |i: &u32| said.set(format!("stage {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(chiller_plant().supply("6.7").back("12.2").efficiency(0.62).chillers(vec!["CH-1".into()]).states(vec!["On, 78%".into()]).on_stage(move |i: &u32| said.set(format!("stage {i}").into())))))
}

#[test]
fn chiller_plant_overrides_copy() {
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
