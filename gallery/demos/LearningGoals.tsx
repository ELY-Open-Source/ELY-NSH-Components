import { View } from "nsh";
import { LearningGoals } from "ely/education";
import { sample } from "../samples/education";

/** 1037 LearningGoals: goals a learner sets: the share met on a ring, the goals to tick as they are met with their target dates, and a field to add a new one. */
export function Demo() {
  return (
    <View class="gap-6">
      <LearningGoals goals={sample.goals} dates={sample.goal_dates} met={sample.goals.slice(0, 1)} />
      <LearningGoals goals={sample.goals} dates={sample.goal_dates} met={[]} variant="card" />
    </View>
  );
}
