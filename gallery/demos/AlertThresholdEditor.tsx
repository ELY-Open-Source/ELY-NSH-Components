import { View } from "nsh";
import { AlertThresholdEditor } from "ely/medical";
import { sample } from "../samples/medical";

/** 0927 AlertThresholdEditor: alert limits for monitored readings: a reading picked, its low and high limits dragged on a range slider, whether to notify the care team, and a key to save. */
export function Demo() {
  return (
    <View class="gap-6">
      <AlertThresholdEditor metrics={sample.threshold_metrics} bounds={[[30, 200, 1], [70, 100, 1], [2, 25, 0.1]]} lows={[50, 92, 3.9]} highs={[120, 100, 10]} units={sample.threshold_units} />
      <AlertThresholdEditor metrics={sample.threshold_metrics} bounds={[[30, 200, 1], [70, 100, 1], [2, 25, 0.1]]} lows={[50, 92, 3.9]} highs={[120, 100, 10]} units={sample.threshold_units} variant="solid" />
    </View>
  );
}
