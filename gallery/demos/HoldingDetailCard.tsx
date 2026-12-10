import { View } from "nsh";
import { HoldingDetailCard } from "ely/finance";
import { sample } from "../samples/finance";

/** 0404 HoldingDetailCard: one holding: its value and return on a stat card, the position's terms listed and close or add one press away. */
export function Demo() {
  return (
    <View class="gap-6">
      <HoldingDetailCard symbol={sample.symbol} value={sample.holding_value} change={sample.holding_change} trend={[150, 158, 164, 171, 182, 189.3]} terms={sample.holding_terms} />
      <HoldingDetailCard symbol={sample.symbol} value={sample.holding_value} change={sample.holding_change} trend={[150, 158, 164, 171, 182, 189.3]} terms={sample.holding_terms} variant="ink" />
    </View>
  );
}
