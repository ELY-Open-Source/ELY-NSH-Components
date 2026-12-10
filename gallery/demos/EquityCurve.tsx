import { View } from "nsh";
import { EquityCurve } from "ely/finance";
import { sample } from "../samples/finance";

/** 0403 EquityCurve: account equity over time against its high-water mark, the period picked on a segmented switch and the return on a readout. */
export function Demo() {
  return (
    <View class="gap-6">
      <EquityCurve equity={[100, 104, 102, 109, 113, 108, 116, 121, 119, 127]} ticks={sample.equity_ticks} />
      <EquityCurve equity={[100, 104, 102, 109, 113, 108, 116, 121, 119, 127]} ticks={sample.equity_ticks} value={3} variant="line" />
    </View>
  );
}
