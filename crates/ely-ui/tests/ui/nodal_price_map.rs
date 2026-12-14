//! 2362 NodalPriceMap: generated from compose; renders and answers its checks.

use ely_nsh_energy::{nodal_price_map};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(nodal_price_map().nodes(vec!["N-104".into(), "N-221".into()]).points(vec![vec![0.0, 1.0, 1.0, 38.2], vec![1.0, 2.0, 3.0, 91.4]]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn nodal_price_map_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:91.40").unwrap(), "missing {}; on screen: {:?}", "text:91.40", app.screen().texts());
    app.press("text:N-221").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("NP_COLUMNS".into(), "QV0S0 | QV0S1".into()), ("NP_DEAREST".into(), "QV1S0".into()), ("NP_EMPTY".into(), "QV2S0".into()), ("NP_SORT".into(), "QV3S0 {column}".into()), ("NP_TITLE".into(), "QV4S0".into()), ("NP_UNITS".into(), "QV5S0 | QV5S1".into()), ("NP_ZONES".into(), "QV6S0 | QV6S1 | QV6S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(nodal_price_map().nodes(vec!["N-104".into(), "N-221".into()]).points(vec![vec![0.0, 1.0, 1.0, 38.2], vec![1.0, 2.0, 3.0, 91.4]]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(nodal_price_map().nodes(vec!["N-104".into(), "N-221".into()]).points(vec![vec![0.0, 1.0, 1.0, 38.2], vec![1.0, 2.0, 3.0, 91.4]]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn nodal_price_map_overrides_copy() {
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
