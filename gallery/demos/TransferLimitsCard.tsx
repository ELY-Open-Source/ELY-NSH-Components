import { View } from "nsh";
import { TransferLimitsCard } from "ely/banking";

/** 0508 TransferLimitsCard: how much of each transfer limit is used: today's on a gauge, each limit on its own bar, a higher limit one key away. */
export function Demo() {
  return (
    <View class="gap-6">
      <TransferLimitsCard used={[1850, 600, 9400]} limits={[5000, 2500, 25000]} currency="USD" />
      <TransferLimitsCard used={[1850, 600, 9400]} limits={[5000, 2500, 25000]} currency="USD" variant="meter" />
    </View>
  );
}
