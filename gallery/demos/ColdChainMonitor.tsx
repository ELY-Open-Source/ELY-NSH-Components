import { View } from "nsh";
import { ColdChainMonitor } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0778 ColdChainMonitor: every cold compartment's temperature on a gauge of its own, door and power state as lamps, the last hours as a trace, and an alert while any is out of range. */
export function Demo() {
  return (
    <View class="gap-6">
      <ColdChainMonitor compartments={sample.compartments} temperatures={[3.4, 4.1, -18.2]} limits={[-25, 8]} doors={[]} trend={sample.cold_trend} />
      <ColdChainMonitor compartments={sample.compartments} temperatures={[3.4, 9.6, -18.2]} limits={[-25, 8]} doors={[1]} trend={sample.cold_trend} variant="meter" />
    </View>
  );
}
