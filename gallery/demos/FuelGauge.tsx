import { View } from "nsh";
import { FuelGauge } from "ely/car";

/** 1619 FuelGauge: the fuel on a needle gauge from empty to full, a reserve lamp that lights low, and the range left. */
export function Demo() {
  return (
    <View class="gap-6">
      <FuelGauge fuel={0.62} range={480} />
      <FuelGauge fuel={0.1} range={64} variant="ink" />
    </View>
  );
}
