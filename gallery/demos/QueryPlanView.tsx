import { View } from "nsh";
import { QueryPlanView } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1229 QueryPlanView: how the database runs a query: a warning when it scans a whole table, the plan as an outline with rows and cost per step, and the cost of each step as tiles. */
export function Demo() {
  return (
    <View class="gap-6">
      <QueryPlanView steps={sample.plan_steps} depths={sample.plan_depths} rows={sample.plan_rows} costs={sample.plan_costs} />
      <QueryPlanView steps={sample.plan_steps} depths={sample.plan_depths} rows={sample.plan_rows} costs={sample.plan_costs} variant="outline" />
    </View>
  );
}
