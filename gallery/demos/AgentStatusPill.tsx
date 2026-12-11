import { View } from "nsh";
import { AgentStatusPill } from "ely/ai";
import { sample } from "../samples/ai";

/** 2560 AgentStatusPill: an agent's state at a glance: a dot for idle, running, waiting or failed, and a key that shows what it is doing. */
export function Demo() {
  return (
    <View class="gap-6">
      <AgentStatusPill state={1} task={sample.pill_task} />
      <AgentStatusPill state={2} task={sample.pill_task_2} variant="outline" />
    </View>
  );
}
