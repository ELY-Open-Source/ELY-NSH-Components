import { View } from "nsh";
import { Gradebook } from "ely/education";
import { sample } from "../samples/education";

/** 0990 Gradebook: every mark for a class: students down, assignments across, each mark editable in place, and each student's average and the class average worked out as marks change. */
export function Demo() {
  return (
    <View class="gap-6">
      <Gradebook assignments={sample.gb_assignments} students={sample.gb_students} marks={sample.gb_marks} />
      <Gradebook assignments={sample.gb_assignments} students={sample.gb_students} marks={sample.gb_marks} variant="sheet" />
    </View>
  );
}
