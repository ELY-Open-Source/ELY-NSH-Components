import { View } from "nsh";
import { ProgressTracker } from "ely/education";
import { sample } from "../samples/education";

/** 0936 ProgressTracker: how far a learner is through a course: the overall share on a ring, the module they are in on a step line, and each module's lessons done against its total as bars. */
export function Demo() {
  return (
    <View class="gap-6">
      <ProgressTracker modules={sample.modules} done={sample.module_done} totals={sample.module_totals} />
      <ProgressTracker modules={sample.modules} done={sample.module_done} totals={sample.module_totals} variant="stacked" />
    </View>
  );
}
