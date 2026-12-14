//! 2213 RemainingUsefulLife: generated from compose; renders and answers its checks.

use ely_nsh_industry::{remaining_useful_life};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(remaining_useful_life().name("Bearing 6205").used(72.0).days(41.0).history(vec![0.9, 0.8, 0.7]).confidence(80.0))))
}

#[test]
fn remaining_useful_life_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Estimated RUL 41/").unwrap(), "missing {}; on screen: {:?}", "label:/Estimated RUL 41/", app.screen().texts());
    assert!(app.screen().matches("text:/80/").unwrap(), "missing {}; on screen: {:?}", "text:/80/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RU_CONFIDENCE".into(), "QV0S0 {n}".into()), ("RU_DAYS".into(), "QV1S0".into()), ("RU_DAY_UNIT".into(), "QV2S0".into()), ("RU_HEALTH".into(), "QV3S0".into()), ("RU_PERCENT".into(), "QV4S0 {value}".into()), ("RU_USED".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(remaining_useful_life().name("Bearing 6205").used(72.0).days(41.0).history(vec![0.9, 0.8, 0.7]).confidence(80.0))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(remaining_useful_life().name("Bearing 6205").used(72.0).days(41.0).history(vec![0.9, 0.8, 0.7]).confidence(80.0))))
}

#[test]
fn remaining_useful_life_overrides_copy() {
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
