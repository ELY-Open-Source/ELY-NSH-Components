import { View } from "nsh";
import { ClusterOverview } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1238 ClusterOverview: a Kubernetes cluster at a glance: its version, node and pod counts, cluster CPU and memory on two gauges, and a grid of every node's CPU, memory and pod load. */
export function Demo() {
  return (
    <View class="gap-6">
      <ClusterOverview version={sample.k8s_version} nodes={sample.k8s_nodes} cpu={sample.node_cpu} memory={sample.node_memory} pods={sample.node_pods} />
      <ClusterOverview version={sample.k8s_version} nodes={sample.k8s_nodes} cpu={sample.node_cpu} memory={sample.node_memory} pods={sample.node_pods} variant="dots" />
    </View>
  );
}
