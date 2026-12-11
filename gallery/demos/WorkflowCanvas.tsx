import { View } from "nsh";
import { WorkflowCanvas } from "ely/ai";
import { sample } from "../samples/ai";

/** 2603 WorkflowCanvas: the workflow board: a key to run it, the nodes patched into a chain to wire and rearrange, and a status line with the node count and the last run. */
export function Demo() {
  return (
    <View class="gap-6">
      <WorkflowCanvas kinds={sample.flow_kinds} status={sample.flow_status} />
      <WorkflowCanvas kinds={sample.flow_kinds} status={sample.flow_status} running variant="blueprint" />
    </View>
  );
}
