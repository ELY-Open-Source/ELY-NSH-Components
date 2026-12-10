import { View } from "nsh";
import { NodePoolPanel } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1240 NodePoolPanel: a cluster's node pools: the pools with machine type and size, then for the chosen pool its node count, an autoscale switch, the autoscale bounds on a two-thumb slider, and a save key. */
export function Demo() {
  return (
    <View class="gap-6">
      <NodePoolPanel pools={sample.node_pools} machines={sample.pool_machines} counts={sample.pool_counts} limit={20} />
      <NodePoolPanel pools={sample.node_pools} machines={sample.pool_machines} counts={sample.pool_counts} limit={20} variant="inset" />
    </View>
  );
}
