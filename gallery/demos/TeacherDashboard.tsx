import { View } from "nsh";
import { TeacherDashboard } from "ely/education";
import { sample } from "../samples/education";

/** 0988 TeacherDashboard: a teacher's day at a glance: classes, students, work to mark and the average on a strip, today's lessons on an agenda, and the students who need attention with the reason. */
export function Demo() {
  return (
    <View class="gap-6">
      <TeacherDashboard values={sample.dash_values} lessons={sample.dash_lessons} students={sample.dash_students} reasons={sample.dash_reasons} />
      <TeacherDashboard values={sample.dash_values} lessons={sample.dash_lessons} students={sample.dash_students} reasons={sample.dash_reasons} variant="compact" />
    </View>
  );
}
