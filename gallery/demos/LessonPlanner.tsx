import { View } from "nsh";
import { LessonPlanner } from "ely/education";
import { sample } from "../samples/education";

/** 0991 LessonPlanner: planning one lesson: its title and date, the objective, the steps in order with room to add and reorder them, the materials as tags, and a key that saves the plan. */
export function Demo() {
  return (
    <View class="gap-6">
      <LessonPlanner title={sample.lessons[3]} date="2026-12-14" objective={sample.plan_objective} steps={sample.plan_steps} materials={sample.plan_materials} />
      <LessonPlanner title={sample.lessons[3]} date="2026-12-14" objective={sample.plan_objective} steps={sample.plan_steps} materials={sample.plan_materials} variant="rows" />
    </View>
  );
}
