//! 0539 MerchantSettlementTable: generated from compose; renders and answers its checks.

use ely_nsh_banking::{merchant_settlement_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(merchant_settlement_table().figures(vec!["$9,210.00".into()]).pages(3).on_page(move |p: &u32| said.set(format!("page {p}").into())))))
}

#[test]
fn merchant_settlement_table_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:$9,210.00").unwrap(), "missing {}; on screen: {:?}", "text:$9,210.00", app.screen().texts());
    app.press("label:Next page").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:page 2").unwrap(), "missing {}; on screen: {:?}", "text:said:page 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MS_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3 | QV0S4 | QV0S5".into()), ("MS_EMPTY".into(), "QV1S0".into()), ("MS_FIGURES".into(), "QV2S0".into()), ("MS_FIGURE_NAMES".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("MS_FILTER".into(), "QV4S0".into()), ("MS_MORE".into(), "QV5S0".into()), ("MS_NEXT".into(), "QV6S0".into()), ("MS_PAGE".into(), "QV7S0 {n}".into()), ("MS_PAGES".into(), "QV8S0".into()), ("MS_PREVIOUS".into(), "QV9S0".into()), ("MS_STATUSES".into(), "QV10S0 | QV10S1 | QV10S2 | QV10S3".into()), ("MS_TITLE".into(), "QV11S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(merchant_settlement_table().figures(vec!["$9,210.00".into()]).pages(3).on_page(move |p: &u32| said.set(format!("page {p}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(merchant_settlement_table().figures(vec!["$9,210.00".into()]).pages(3).on_page(move |p: &u32| said.set(format!("page {p}").into())))))
}

#[test]
fn merchant_settlement_table_overrides_copy() {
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
