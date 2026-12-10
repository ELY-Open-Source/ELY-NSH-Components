import { View } from "nsh";
import { CohortCompare } from "ely/education";
import { sample } from "../samples/education";

/** 1040 CohortCompare: two groups of learners side by side: menus for the two cohorts, their scores across skills overlaid on a radar, and the gap on each skill as figures. */
export function Demo() {
  return (
    <View class="gap-6">
      <CohortCompare cohorts={sample.cohorts} skills={sample.skills} scores={sample.cohort_scores} />
      <CohortCompare cohorts={sample.cohorts} skills={sample.skills} scores={sample.cohort_scores} variant="outline" />
    </View>
  );
}
