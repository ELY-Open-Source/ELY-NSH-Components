import { View } from "nsh";
import { DataResidency } from "ely/ai";
import { sample } from "../samples/ai";

/** 2633 DataResidency: where data is kept: the region to pick with its latency, where storage, processing and backups then sit, and a note on what moves. */
export function Demo() {
  return (
    <View class="gap-6">
      <DataResidency regions={sample.regions} latencies={sample.region_latency} value={0} facts={sample.region_facts} />
      <DataResidency regions={sample.regions} latencies={sample.region_latency} value={1} facts={sample.region_facts} variant="list" />
    </View>
  );
}
