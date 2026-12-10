import { View } from "nsh";
import { CourseSyllabus } from "ely/education";
import { sample } from "../samples/education";

/** 0933 CourseSyllabus: a course's plan, week by week: the totals on a strip, then each week with its lessons and due work nested under it in an outline table. */
export function Demo() {
  return (
    <View class="gap-6">
      <CourseSyllabus title={sample.courses[0]} rows={sample.syllabus_rows} depths={sample.syllabus_depths} totals={sample.syllabus_totals} />
      <CourseSyllabus title={sample.courses[0]} rows={sample.syllabus_rows} depths={sample.syllabus_depths} totals={sample.syllabus_totals} variant="outline" />
    </View>
  );
}
