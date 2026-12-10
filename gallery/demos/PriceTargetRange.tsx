import { View } from "nsh";
import { PriceTargetRange } from "ely/finance";

/** 0423 PriceTargetRange: the analysts' low, mean and high targets on one rail with today's price riding it, the implied upside on a readout. */
export function Demo() {
  return (
    <View class="gap-6">
      <PriceTargetRange targets={[158, 221.5, 275]} price={189.34} />
      <PriceTargetRange targets={[158, 176, 205]} price={189.34} size="large" />
    </View>
  );
}
