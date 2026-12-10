import { View } from "nsh";
import { VisualAcuityChart } from "ely/medical";
import { sample } from "../samples/medical";

/** 0889 VisualAcuityChart: an eye chart test: the chart's lines on a display, the eye under test, each line marked read or missed to move down, and the acuity of the last line read. */
export function Demo() {
  return (
    <View class="gap-6">
      <VisualAcuityChart lines={sample.chart_lines} scores={sample.acuity} />
      <VisualAcuityChart lines={sample.chart_lines} scores={sample.acuity} variant="reflective" size="large" />
    </View>
  );
}
