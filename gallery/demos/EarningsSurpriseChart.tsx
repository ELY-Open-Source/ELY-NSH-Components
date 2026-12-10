import { View } from "nsh";
import { EarningsSurpriseChart } from "ely/finance";
import { sample } from "../samples/finance";

/** 0421 EarningsSurpriseChart: reported against expected EPS per quarter as paired dots, beats and misses counted on a strip. */
export function Demo() {
  return (
    <View class="gap-6">
      <EarningsSurpriseChart quarters={sample.quarters} estimates={[1.43, 1.50, 1.35, 2.10, 1.62, 1.58]} actuals={[1.52, 1.53, 1.40, 2.18, 1.65, 1.49]} />
      <EarningsSurpriseChart quarters={sample.quarters} estimates={[1.43, 1.50, 1.35, 2.10, 1.62, 1.58]} actuals={[1.52, 1.53, 1.40, 2.18, 1.65, 1.49]} variant="bubble" />
    </View>
  );
}
