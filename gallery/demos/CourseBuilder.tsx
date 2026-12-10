import { View } from "nsh";
import { CourseBuilder } from "ely/education";
import { sample } from "../samples/education";

/** 1005 CourseBuilder: laying out a course: its modules in order with their item counts, the items in the module chosen, a menu to add a lesson, quiz or assignment to it, and a switch that publishes the course. */
export function Demo() {
  return (
    <View class="gap-6">
      <CourseBuilder modules={sample.modules} counts={sample.module_counts} items={sample.module_items} homes={sample.module_homes} live={false} />
      <CourseBuilder modules={sample.modules} counts={sample.module_counts} items={sample.module_items} homes={sample.module_homes} live={true} variant="row" />
    </View>
  );
}
