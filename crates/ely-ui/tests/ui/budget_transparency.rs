//! 2522 BudgetTransparency: generated from compose; renders and answers its checks.

use ely_nsh_gov::{budget_transparency};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(budget_transparency().years(vec!["2025".into(), "2026".into()]).departments(vec!["Transport".into()]).budget(vec![820.0]).spent(vec![790.0]).on_year(move |i: &u32| said.set(format!("year {i}").into())))))
}

#[test]
fn budget_transparency_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Transport$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Transport$/i", app.screen().texts());
    app.press("text:/^2026$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:year 1").unwrap(), "missing {}; on screen: {:?}", "text:said:year 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("BT_PLAN".into(), "QV0S0".into()), ("BT_SERIES".into(), "QV1S0 | QV1S1".into()), ("BT_SPENDING".into(), "QV2S0".into()), ("BT_UNIT".into(), "QV3S0".into()), ("BT_YEAR".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(budget_transparency().years(vec!["2025".into(), "2026".into()]).departments(vec!["Transport".into()]).budget(vec![820.0]).spent(vec![790.0]).on_year(move |i: &u32| said.set(format!("year {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(budget_transparency().years(vec!["2025".into(), "2026".into()]).departments(vec!["Transport".into()]).budget(vec![820.0]).spent(vec![790.0]).on_year(move |i: &u32| said.set(format!("year {i}").into())))))
}

#[test]
fn budget_transparency_overrides_copy() {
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
