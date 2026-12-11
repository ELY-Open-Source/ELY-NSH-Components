import { View } from "nsh";
import { RunInspector } from "ely/ai";
import { sample } from "../samples/ai";

/** 2612 RunInspector: one workflow run: the nodes it passed in order with their times, the output of the node picked, and the run's total time. */
export function Demo() {
  return (
    <View class="gap-6">
      <RunInspector nodes={sample.run_nodes} times={sample.run_node_times} outputs={sample.run_outputs} total="3.8 s" />
      <RunInspector nodes={sample.run_nodes} times={sample.run_node_times} outputs={sample.run_outputs} total="3.8 s" variant="ledger" />
    </View>
  );
}
