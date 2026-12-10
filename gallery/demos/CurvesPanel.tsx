import { View } from "nsh";
import { CurvesPanel } from "ely/video";

/** 1407 CurvesPanel: the grade's curves: the channel to shape, its curve, and a key to reset it. */
export function Demo() {
  return (
    <View class="gap-6">
      <CurvesPanel points={[0, 0.04, 0.25, 0.2, 0.75, 0.82, 1, 0.97]} />
      <CurvesPanel points={[0, 0, 1, 1]} variant="dots" />
    </View>
  );
}
