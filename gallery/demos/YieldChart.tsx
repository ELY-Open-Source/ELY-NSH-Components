import { View } from "nsh";
import { YieldChart } from "ely/industry";
import { sample } from "../samples/industry";

/** 2259 YieldChart: first-pass yield over time: the latest yield as a figure, the yield against the target as a chart, and how many periods fell short. */
export function Demo() {
  return (
    <View class="gap-6">
      <YieldChart ticks={sample.weeks} yields={[96.2, 97.4, 95.8, 98.1, 98.6, 97.9]} target={97} />
      <YieldChart ticks={sample.weeks} yields={[93.5, 94.8, 96.0, 95.2, 96.7, 97.3]} target={97} variant="area" />
    </View>
  );
}
