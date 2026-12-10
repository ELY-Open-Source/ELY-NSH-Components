import { View } from "nsh";
import { WeightTrend } from "ely/medical";
import { sample } from "../samples/medical";

/** 0917 WeightTrend: body weight over weeks: the latest weight and the change since the first week, the trend against the goal, and today's weight logged. */
export function Demo() {
  return (
    <View class="gap-6">
      <WeightTrend weeks={sample.weight_weeks} weights={sample.weights} goal={78} />
      <WeightTrend weeks={sample.weight_weeks} weights={sample.weights} goal={78} variant="area" />
    </View>
  );
}
