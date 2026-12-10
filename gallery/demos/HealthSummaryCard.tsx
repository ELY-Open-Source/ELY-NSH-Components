import { View } from "nsh";
import { HealthSummaryCard } from "ely/medical";
import { sample } from "../samples/medical";

/** 0818 HealthSummaryCard: a patient's latest vitals at a glance: each reading on a strip, the weight trend under it, and when it was last updated. */
export function Demo() {
  return (
    <View class="gap-6">
      <HealthSummaryCard names={sample.vital_names} values={sample.vital_values} trend={sample.weight_trend} updated={sample.updated} />
      <HealthSummaryCard names={sample.vital_names} values={sample.vital_values} trend={sample.weight_trend} updated={sample.updated} variant="ink" />
    </View>
  );
}
