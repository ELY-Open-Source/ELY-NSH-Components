import { View } from "nsh";
import { DifferentiationGroups } from "ely/education";
import { sample } from "../samples/education";

/** 1002 DifferentiationGroups: sorting a class by need: each student placed by mastery and pace on a chart, the support, core and stretch groups as columns to move students between, and a key that regroups them by score. */
export function Demo() {
  return (
    <View class="gap-6">
      <DifferentiationGroups students={sample.class_names} points={sample.diff_points} groups={sample.diff_groups} />
      <DifferentiationGroups students={sample.class_names} points={sample.diff_points} groups={sample.diff_groups} variant="lanes" />
    </View>
  );
}
