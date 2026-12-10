import { View } from "nsh";
import { StudyPlanCalendar } from "ely/education";
import { sample } from "../samples/education";

/** 1043 StudyPlanCalendar: a learner's study plan for the week: hours planned against the goal on a lamp bar, the study blocks on the week, and keys to add a block or let the plan fill the week. */
export function Demo() {
  return (
    <View class="gap-6">
      <StudyPlanCalendar start="2026-12-14" blocks={sample.study_blocks} goal={8} />
      <StudyPlanCalendar start="2026-12-14" blocks={sample.study_blocks} goal={8} variant="day" />
    </View>
  );
}
