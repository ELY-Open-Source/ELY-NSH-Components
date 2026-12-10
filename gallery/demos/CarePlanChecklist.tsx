import { View } from "nsh";
import { CarePlanChecklist } from "ely/medical";
import { sample } from "../samples/medical";

/** 0829 CarePlanChecklist: the steps of a care plan to tick off, each with a line of how, and a bar showing how much of the plan is done. */
export function Demo() {
  return (
    <View class="gap-6">
      <CarePlanChecklist tasks={sample.care_tasks} hints={sample.care_hints} done={sample.care_tasks.slice(0, 2)} />
      <CarePlanChecklist tasks={sample.care_tasks} hints={sample.care_hints} done={[]} variant="card" />
    </View>
  );
}
