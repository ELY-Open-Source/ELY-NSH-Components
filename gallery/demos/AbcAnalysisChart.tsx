import { View } from "nsh";
import { AbcAnalysisChart } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0750 AbcAnalysisChart: SKUs ranked A, B and C: each class's share of stock value as a pie, how many SKUs fall in each as bars, and the cut-offs as readings. */
export function Demo() {
  return (
    <View class="gap-6">
      <AbcAnalysisChart value={[812000, 151000, 49000]} counts={[124, 310, 1022]} cuts={sample.abc_cuts} currency="EUR" />
      <AbcAnalysisChart value={[812000, 151000, 49000]} counts={[124, 310, 1022]} cuts={sample.abc_cuts} currency="EUR" variant="donut" />
    </View>
  );
}
