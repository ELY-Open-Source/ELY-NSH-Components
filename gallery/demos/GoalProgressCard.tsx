import { View } from "nsh";
import { GoalProgressCard } from "ely/finance";
import { sample } from "../samples/finance";

/** 0417 GoalProgressCard: a savings goal: saved against target on a ring, the date it is on track for and the monthly amount that would close the gap. */
export function Demo() {
  return (
    <View class="gap-6">
      <GoalProgressCard goal={sample.goal} saved={42800} target={80000} terms={sample.goal_terms} />
      <GoalProgressCard goal={sample.goal} saved={71000} target={80000} terms={sample.goal_terms} variant="segments" />
    </View>
  );
}
