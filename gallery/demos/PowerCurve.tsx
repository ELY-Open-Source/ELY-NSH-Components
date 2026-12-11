import { View } from "nsh";
import { PowerCurve } from "ely/energy";
import { sample } from "../samples/energy";

/** 2327 PowerCurve: the power curve: the warranted curve and measured ten-minute points by wind speed, and how far the measured energy runs from the curve. */
export function Demo() {
  return (
    <View class="gap-6">
      <PowerCurve speeds={[3, 5, 7, 9, 11, 13]} warranted={[30, 410, 1180, 2280, 3050, 3300]} measured={sample.curve_points} deviation="-3.1%" />
      <PowerCurve speeds={[3, 5, 7, 9, 11, 13]} warranted={[30, 410, 1180, 2280, 3050, 3300]} measured={sample.curve_points} deviation="+0.6%" variant="bubble" />
    </View>
  );
}
