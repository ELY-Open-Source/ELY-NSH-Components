//! Runtime per-domain copy override: fallback, full replacement, placeholders, reset, isolation, validation, and theme switch.

use std::collections::BTreeMap;

use ely_nsh_banking::amount_keypad;
use ely_nsh_finance::algo_order_panel;
use nsh_core::prelude::*;

use crate::{restyle_rebuilds, start};

#[component]
fn Probe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_banking::copy::register();
    let status = signal(SharedString::from("init"));
    on_key("ctrl+shift+f1", move |_| {
        let mut map = BTreeMap::new();
        map.insert("AO_TITLE".into(), "算法委托".into());
        map.insert("AO_QTY".into(), "共 {qty} 股".into());
        ely_nsh_base::copy::set("finance", map).unwrap();
        let cur = ely_nsh_base::copy::current("finance").unwrap();
        status.set(SharedString::from(format!("f1:{}|{}", cur["AO_TITLE"], cur["AO_START_ALGO"])));
    });
    on_key("ctrl+shift+f2", move |_| {
        let mut map = BTreeMap::new();
        map.insert("AO_START_ALGO".into(), "启动算法".into());
        ely_nsh_base::copy::set("finance", map).unwrap();
        status.set("f2:replaced".into());
    });
    on_key("ctrl+shift+f3", move |_| {
        let mut map = BTreeMap::new();
        map.insert("AK_DONE".into(), "继续转账".into());
        ely_nsh_base::copy::set("banking", map).unwrap();
        status.set("f3:banking".into());
    });
    on_key("ctrl+shift+f4", move |_| {
        let e1 = ely_nsh_base::copy::set("no_such_domain", BTreeMap::new()).is_err();
        let e2 = ely_nsh_base::copy::set("finance", BTreeMap::from([("NO_SUCH_KEY".into(), "X".into())])).is_err();
        let e3 = ely_nsh_base::copy::set("finance", BTreeMap::from([("AO_STRATEGIES".into(), "ONLY_ONE".into())])).is_err();
        let e4 = ely_nsh_base::copy::set("finance", BTreeMap::from([("AO_QTY".into(), "股".into())])).is_err();
        let e5 = ely_nsh_base::copy::set("finance", BTreeMap::from([("AL_LABELS".into(), "A | B | C | D | E".into())])).is_err();
        status.set(SharedString::from(format!("f4:{e1}:{e2}:{e3}:{e4}:{e5}")));
    });
    on_key("ctrl+shift+f5", move |_| {
        ely_nsh_base::copy::reset("finance").unwrap();
        status.set("f5:reset-finance".into());
    });
    on_key("ctrl+shift+f6", move |_| {
        ely_nsh_base::copy::reset_all().unwrap();
        status.set("f6:reset-all".into());
    });
    scroll().child(
        view()
            .child(text(move || status.get()))
            .child(algo_order_panel().qty(500.0))
            .child(amount_keypad().currency("USD").max(1000.0)),
    )
}

#[test]
fn copy_override_semantics_and_theme_stability() {
    let (mut app, seen) = start::<Probe>();
    assert!(app.shows("ALGO ORDER") && app.shows("START ALGO") && app.shows("CONTINUE"), "{:?}", app.screen().texts());

    // Partial override + placeholder + fallback + current()
    app.press_key("ctrl+shift+f1").unwrap();
    assert!(app.settle());
    assert!(app.shows("f1:算法委托|Start algo"), "{:?}", app.screen().texts());
    assert!(app.shows("算法委托") && app.shows("共 500 股") && app.shows("START ALGO") && app.shows("CONTINUE"), "{:?}", app.screen().texts());

    // Switching themes while copy is overridden keeps overrides and rebuilds 0 views.
    let rebuilt = restyle_rebuilds(&mut app, &seen);
    assert!(rebuilt.is_empty(), "theme switch rebuilt views after copy override: {rebuilt:?}");
    assert!(app.shows("算法委托") && app.shows("共 500 股"), "{:?}", app.screen().texts());

    // Full replacement clears keys omitted from the second map.
    app.press_key("ctrl+shift+f2").unwrap();
    assert!(app.settle());
    assert!(app.shows("ALGO ORDER") && app.shows("启动算法") && !app.shows("算法委托"), "{:?}", app.screen().texts());

    // Cross-domain isolation: banking overrides without touching finance.
    app.press_key("ctrl+shift+f3").unwrap();
    assert!(app.settle());
    assert!(app.shows("启动算法") && app.shows("继续转账"), "{:?}", app.screen().texts());

    // Invalid updates return Err and keep existing overrides untouched.
    app.press_key("ctrl+shift+f4").unwrap();
    assert!(app.settle());
    assert!(app.shows("f4:true:true:true:true:true") && app.shows("启动算法") && app.shows("继续转账"), "{:?}", app.screen().texts());

    // reset("finance") restores finance only; banking keeps its override.
    app.press_key("ctrl+shift+f5").unwrap();
    assert!(app.settle());
    assert!(app.shows("START ALGO") && !app.shows("启动算法") && app.shows("继续转账"), "{:?}", app.screen().texts());

    // reset_all() restores banking too.
    app.press_key("ctrl+shift+f6").unwrap();
    assert!(app.settle());
    assert!(app.shows("CONTINUE") && !app.shows("继续转账"), "{:?}", app.screen().texts());
}
