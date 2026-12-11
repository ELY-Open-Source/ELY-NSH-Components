import { View } from "nsh";
import { AgentRunTimeline } from "ely/ai";
import { sample } from "../samples/ai";

/** 2546 AgentRunTimeline: an agent run step by step: the run with its time so far, how many steps are done of the total, and each step on a timeline opening to its detail. */
export function Demo() {
  return (
    <View class="gap-6">
      <AgentRunTimeline run={sample.run_name} elapsed="2:48" steps={sample.run_steps} times={sample.run_times} details={sample.run_details} current={3} />
      <AgentRunTimeline run={sample.run_name} elapsed="4:05" steps={sample.run_steps} times={sample.run_times} details={sample.run_details} current={5} variant="ledger" />
    </View>
  );
}
