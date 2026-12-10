import { View } from "nsh";
import { GlucoseTrend } from "ely/medical";
import { sample } from "../samples/medical";

/** 0916 GlucoseTrend: blood glucose from a sensor: the latest reading on an LCD with a lamp lit while it is in range, the day's readings against the target band, and the share of time in range. */
export function Demo() {
  return (
    <View class="gap-6">
      <GlucoseTrend times={sample.glucose_times} values={sample.glucose} low={3.9} high={10} />
      <GlucoseTrend times={sample.glucose_times} values={sample.glucose} low={3.9} high={7.8} variant="area" />
    </View>
  );
}
