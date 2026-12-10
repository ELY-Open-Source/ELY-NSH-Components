import { View } from "nsh";
import { IndicatorPanel } from "ely/finance";
import { sample } from "../samples/finance";

/** 0370 IndicatorPanel: an oscillator under the price, the study picked from a menu and its period set on a knob. */
export function Demo() {
  return (
    <View class="gap-6">
      <IndicatorPanel studies={[[38, 44, 52, 61, 68, 72, 64], [-0.4, -0.1, 0.2, 0.5, 0.4, 0.1, -0.2], [20, 35, 60, 82, 76, 55, 40]]} ticks={sample.session_ticks} period={14} />
      <IndicatorPanel studies={[[38, 44, 52, 61, 68, 72, 64], [-0.4, -0.1, 0.2, 0.5, 0.4, 0.1, -0.2], [20, 35, 60, 82, 76, 55, 40]]} ticks={sample.session_ticks} value={2} period={9} variant="ink" />
    </View>
  );
}
