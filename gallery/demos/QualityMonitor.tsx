import { View } from "nsh";
import { QualityMonitor } from "ely/ai";
import { sample } from "../samples/ai";

/** 2637 QualityMonitor: answer quality in production: today's groundedness, helpfulness and safety, and each score by day against its floor. */
export function Demo() {
  return (
    <View class="gap-6">
      <QualityMonitor figures={sample.qm_figures} days={sample.week_days} scores={[[0.92, 0.93, 0.91, 0.9, 0.92, 0.93, 0.91], [0.86, 0.88, 0.87, 0.82, 0.84, 0.88, 0.88], [0.99, 0.99, 0.98, 0.99, 0.99, 1, 0.99]]} floor={0.8} />
      <QualityMonitor figures={sample.qm_figures} days={sample.week_days} scores={[[0.92, 0.93, 0.91, 0.9, 0.92, 0.93, 0.91], [0.86, 0.88, 0.87, 0.82, 0.84, 0.78, 0.76], [0.99, 0.99, 0.98, 0.99, 0.99, 1, 0.99]]} floor={0.8} variant="area" />
    </View>
  );
}
