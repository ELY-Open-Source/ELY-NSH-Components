import { View } from "nsh";
import { ConditionMonitoring } from "ely/industry";
import { sample } from "../samples/industry";

/** 2212 ConditionMonitoring: condition across the fleet: each asset by each measure as a health grid, worst in the strongest tone, with a legend, a cell to open, and the asset that needs care first. */
export function Demo() {
  return (
    <View class="gap-6">
      <ConditionMonitoring assets={sample.cm_assets} measures={sample.cm_measures} values={[[0.1, 0.2, 0.1, 0.0], [0.4, 0.3, 0.6, 0.2], [0.8, 0.5, 0.3, 0.4], [0.2, 0.1, 0.2, 0.1], [0.3, 0.7, 0.2, 0.5]]} />
      <ConditionMonitoring assets={sample.cm_assets} measures={sample.cm_measures} values={[[0.2, 0.1, 0.1, 0.1], [0.3, 0.4, 0.2, 0.2], [0.5, 0.3, 0.3, 0.6], [0.1, 0.1, 0.2, 0.1], [0.2, 0.3, 0.9, 0.4]]} variant="dots" />
    </View>
  );
}
