//! 2476 ParkingOccupancy: generated from compose; renders and answers its checks.

use ely_gov::{parking_occupancy};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(parking_occupancy().lots(vec!["Station P1".into()]).free(vec![42]).total(vec![300]).on_select(move |i: &u32| said.set(format!("lot {i}").into())))))
}

#[test]
fn parking_occupancy_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Station P1$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:lot 0").unwrap(), "missing {}; on screen: {:?}", "text:said:lot 0", app.screen().texts());
}
