import { View } from "nsh";
import { PlanChecklist } from "ely/ai";
import { sample } from "../samples/ai";

/** 2549 PlanChecklist: the agent's plan: a ring for the share done, each step to tick, and a key to approve the plan. */
export function Demo() {
  return (
    <View class="gap-6">
      <PlanChecklist steps={sample.plan_steps} done={sample.plan_done} />
      <PlanChecklist steps={sample.plan_steps} done={sample.plan_done} variant="card" />
    </View>
  );
}
