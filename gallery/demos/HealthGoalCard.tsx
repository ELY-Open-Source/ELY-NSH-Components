import { View } from "nsh";
import { HealthGoalCard } from "ely/medical";
import { sample } from "../samples/medical";

/** 0828 HealthGoalCard: a health goal and how far along it is: a ring filling toward the target, today's figure against it, the streak of days kept, and a key to log progress. */
export function Demo() {
  return (
    <View class="gap-6">
      <HealthGoalCard goal={sample.goals[0]} value={6200} target={8000} unit={sample.goal_units[0]} streak={4} />
      <HealthGoalCard goal={sample.goals[1]} value={1.6} target={2} unit={sample.goal_units[1]} streak={11} variant="segments" size="large" />
    </View>
  );
}
