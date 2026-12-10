import { View } from "nsh";
import { Traceability } from "ely/industry";
import { sample } from "../samples/industry";

/** 2234 Traceability: tracing a unit: its serial to search, each process step it went through with when, and the material lots it was built from. */
export function Demo() {
  return (
    <View class="gap-6">
      <Traceability serial="SN-24-004218" steps={sample.route} times={sample.route_times} materials={sample.trace_materials} lots={sample.trace_lots} />
      <Traceability serial="SN-24-004219" steps={sample.route} times={sample.route_times} materials={sample.trace_materials} lots={sample.trace_lots} variant="ledger" />
    </View>
  );
}
