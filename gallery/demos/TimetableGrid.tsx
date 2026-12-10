import { View } from "nsh";
import { TimetableGrid } from "ely/education";
import { sample } from "../samples/education";

/** 1007 TimetableGrid: a week's timetable: the class picked from a menu, periods down and weekdays across with the subject and room in each cell, and the period chosen read out day by day. */
export function Demo() {
  return (
    <View class="gap-6">
      <TimetableGrid classes={sample.class_list} periods={sample.periods} cells={sample.timetable} />
      <TimetableGrid classes={sample.class_list} periods={sample.periods} cells={sample.timetable} variant="ledger" />
    </View>
  );
}
