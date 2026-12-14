//! 0685 SalesOverviewChart: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{sales_overview_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(sales_overview_chart().current(vec![1.0, 2.0]).previous(vec![1.0, 1.5]).ticks(vec!["MON".into(), "TUE".into()]).on_range(move |i: &u32| said.set(format!("range {i}").into()))))
}

#[test]
fn sales_overview_chart_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:90D").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:range 2").unwrap(), "missing {}; on screen: {:?}", "text:said:range 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SV_HIDDEN".into(), "QV0S0".into()), ("SV_LEGEND".into(), "QV1S0".into()), ("SV_RANGE".into(), "QV2S0".into()), ("SV_RANGES".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("SV_SERIES".into(), "QV4S0 | QV4S1".into()), ("SV_TITLE".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(sales_overview_chart().current(vec![1.0, 2.0]).previous(vec![1.0, 1.5]).ticks(vec!["MON".into(), "TUE".into()]).on_range(move |i: &u32| said.set(format!("range {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(sales_overview_chart().current(vec![1.0, 2.0]).previous(vec![1.0, 1.5]).ticks(vec!["MON".into(), "TUE".into()]).on_range(move |i: &u32| said.set(format!("range {i}").into()))))
}

#[test]
fn sales_overview_chart_overrides_copy() {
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
