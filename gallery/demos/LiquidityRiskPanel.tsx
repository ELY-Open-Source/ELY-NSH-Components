import { View } from "nsh";
import { LiquidityRiskPanel } from "ely/finance";
import { sample } from "../samples/finance";

/** 0453 LiquidityRiskPanel: how fast the book could be sold: value by days to liquidate as a histogram, the share sellable in a day on a ring. */
export function Demo() {
  return (
    <View class="gap-6">
      <LiquidityRiskPanel buckets={sample.liquidity_buckets} values={[64, 18, 9, 6, 3]} />
      <LiquidityRiskPanel buckets={sample.liquidity_buckets} values={[38, 22, 17, 14, 9]} variant="inset" />
    </View>
  );
}
