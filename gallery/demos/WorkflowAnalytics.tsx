import { View } from "nsh";
import { WorkflowAnalytics } from "ely/ai";
import { sample } from "../samples/ai";

/** 2621 WorkflowAnalytics: how a workflow is doing: runs, success rate, p95 time and cost, runs each day, and failures by node. */
export function Demo() {
  return (
    <View class="gap-6">
      <WorkflowAnalytics figures={sample.wa_figures} days={sample.week_days} runs={[160, 182, 201, 176, 220, 90, 64]} nodes={sample.wa_nodes} failures={[14, 6, 3, 1]} />
      <WorkflowAnalytics figures={sample.wa_figures} days={sample.week_days} runs={[160, 182, 201, 176, 220, 90, 64]} nodes={sample.wa_nodes} failures={[14, 6, 3, 1]} variant="area" />
    </View>
  );
}
