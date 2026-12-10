import { View } from "nsh";
import { FeeEstimator } from "ely/finance";

/** 0394 FeeEstimator: what a trade costs on a market: commission, exchange fee and stamp tax itemised and totalled as the notional changes. */
export function Demo() {
  return (
    <View class="gap-6">
      <FeeEstimator rates={[[3, 0.5, 0], [5, 0.3, 13], [8, 0.5, 10]]} notional={25000} />
      <FeeEstimator rates={[[3, 0.5, 0], [5, 0.3, 13], [8, 0.5, 10]]} notional={25000} value={1} variant="cells" size="small" />
    </View>
  );
}
