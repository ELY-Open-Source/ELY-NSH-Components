import { View } from "nsh";
import { YieldCurveChart } from "ely/finance";
import { sample } from "../samples/finance";

/** 0434 YieldCurveChart: treasury yields across maturities today, a month and a year ago, the 2s10s and 3m10y spreads on a strip, inversion flagged. */
export function Demo() {
  return (
    <View class="gap-6">
      <YieldCurveChart maturities={sample.maturities} curves={[[5.31, 5.12, 4.81, 4.52, 4.38, 4.31, 4.33, 4.51], [5.28, 5.05, 4.70, 4.41, 4.29, 4.25, 4.30, 4.49], [5.45, 5.30, 4.95, 4.30, 4.02, 3.88, 3.81, 3.95]]} />
      <YieldCurveChart maturities={sample.maturities} curves={[[5.31, 5.12, 4.81, 4.52, 4.38, 4.31, 4.33, 4.51], [5.28, 5.05, 4.70, 4.41, 4.29, 4.25, 4.30, 4.49]]} variant="area" />
    </View>
  );
}
