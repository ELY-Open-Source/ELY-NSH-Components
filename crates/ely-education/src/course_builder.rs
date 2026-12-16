//! 1005 CourseBuilder: laying out a course: its modules in order with their item counts, the items in the module chosen, a menu to add a lesson, quiz or assignment to it, and a switch that publishes the course. (compose 06b0671c)

use ely_nsh_base::{DropdownMenuVariant, ListVariant, Size, StackVariant, StepsNavVariant, dropdown_menu, list, stack, steps_nav, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CourseBuilder`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CourseBuilderProps {
    /// The modules.
    #[prop(default)]
    pub modules: Prop<Vec<SharedString>>,
    /// Each module's item count.
    #[prop(default)]
    pub counts: Prop<Vec<SharedString>>,
    /// Every item.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// Each item's module.
    #[prop(default)]
    pub homes: Prop<Vec<u32>>,
    /// The course is published.
    #[prop(default)]
    pub live: Prop<bool>,
    /// Column or row of modules.
    #[prop(default)]
    pub variant: Prop<CourseBuilderVariant>,
}

/// The looks of [`CourseBuilder`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CourseBuilderVariant {
    /// A column.
    #[default]
    Column,
    /// A row.
    Row,
}

/// What a [`CourseBuilder`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CourseBuilderEvent {
    /// Adding a lesson, quiz or assignment was asked for.
    #[args(module, kind)]
    Add(u32, u32),
    /// Publishing was switched.
    #[args(live)]
    Publish(bool),
}

/// laying out a course: its modules in order with their item counts, the items in the module chosen, a menu to add a lesson, quiz or assignment to it, and a switch that publishes the course.
#[component]
pub fn CourseBuilder(props: CourseBuilderProps, cx: Scope<CourseBuilderEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            steps_nav().label(copy::CB_MODULES()).steps(props.modules).descriptions(props.counts).current(Prop::bind(move || at.get())).step(copy::CB_MODULE()).done(copy::CB_DONE())
                                .variant(Prop::bind(move || match props.variant.get() { CourseBuilderVariant::Column => StepsNavVariant::Column, CourseBuilderVariant::Row => StepsNavVariant::Row }))
                                .on_change(move |i: &u32| at.set(*i))
                        )
                        .child(
                            list().label(copy::CB_ITEMS()).empty(copy::CB_EMPTY()).variant(ListVariant::Index)
                                .items(Prop::bind(move || props.items.with(|it| props.homes.with(|h| it.iter().zip(h).filter(|(_, m)| **m == at.get()).map(|(x, _)| x.clone()).collect::<Vec<_>>()))))
                        )
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            dropdown_menu().label(copy::CB_ADD_LABEL()).trigger(copy::CB_ADD()).items(ely_nsh_base::copy::parts(copy::CB_KINDS()).into_iter().map(SharedString::from).collect::<Vec<_>>()).checked(copy::CB_CHECKED()).variant(DropdownMenuVariant::Field).size(Size::Small)
                                .on_change(move |k: &u32| cx.emit(CourseBuilderEvent::Add(at.get(), *k)))
                        )
                        .child(
                            switch().label(copy::CB_PUBLISH()).on(copy::CB_LIVE()).off(copy::CB_DRAFT()).checked(props.live).size(Size::Small).on_change(move |v: &bool| cx.emit(CourseBuilderEvent::Publish(*v)))
                        )
                )
        })
    })
}
