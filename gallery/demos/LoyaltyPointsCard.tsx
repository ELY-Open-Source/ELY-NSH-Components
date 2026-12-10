import { View } from "nsh";
import { LoyaltyPointsCard } from "ely/commerce";

/** 0669 LoyaltyPointsCard: the points balance as a reading with its recent trace, a bar to the next reward and a key to redeem once there. */
export function Demo() {
  return (
    <View class="gap-6">
      <LoyaltyPointsCard points={3420} goal={5000} trend={[1800, 2210, 2650, 2900, 3420]} />
      <LoyaltyPointsCard points={5260} goal={5000} trend={[3100, 3900, 4400, 4980, 5260]} variant="ink" />
    </View>
  );
}
