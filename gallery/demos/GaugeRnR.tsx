import { View } from "nsh";
import { GaugeRnR } from "ely/industry";

/** 2249 GaugeRnR: a gauge study: the share of variation from the gauge on a readout with its verdict, where the variation comes from as a ring, and the distinct categories it can tell apart. */
export function Demo() {
  return (
    <View class="gap-6">
      <GaugeRnR gauge="CMM-2 Bore probe" grr={8.6} sources={[6.1, 2.5, 91.4]} categories={14} />
      <GaugeRnR gauge="Caliper C-17" grr={24.2} sources={[16.0, 8.2, 75.8]} categories={5} variant="donut" />
    </View>
  );
}
