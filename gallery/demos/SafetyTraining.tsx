import { View } from "nsh";
import { SafetyTraining } from "ely/industry";
import { sample } from "../samples/industry";

/** 2279 SafetyTraining: safety training for a person: each course with how far through and when it is due, how many are overdue, and a course to start. */
export function Demo() {
  return (
    <View class="gap-6">
      <SafetyTraining person="R. Ortiz" courses={sample.courses} progress={[100, 60, 0, 100, 20]} due={sample.course_due} overdue={1} />
      <SafetyTraining person="M. Chen" courses={sample.courses} progress={[100, 100, 80, 100, 100]} due={sample.course_due} overdue={0} variant="cells" />
    </View>
  );
}
