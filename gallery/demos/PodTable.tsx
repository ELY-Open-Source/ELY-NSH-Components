import { View } from "nsh";
import { PodTable } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1239 PodTable: the pods in a cluster: a switch between namespaces, counts by phase, the pods as a table of name, phase, restarts and age, and a confirm to delete the chosen pod. */
export function Demo() {
  return (
    <View class="gap-6">
      <PodTable namespaces={sample.namespaces} owners={sample.pod_spaces} pods={sample.pods} phases={sample.pod_phases} restarts={sample.pod_restarts} ages={sample.pod_ages} />
      <PodTable namespaces={sample.namespaces} owners={sample.pod_spaces} pods={sample.pods} phases={sample.pod_phases} restarts={sample.pod_restarts} ages={sample.pod_ages} variant="ledger" />
    </View>
  );
}
