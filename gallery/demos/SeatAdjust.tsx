import { View } from "nsh";
import { SeatAdjust } from "ely/saas";

/** 1120 SeatAdjust: changing how many seats are paid for: the count stepped up or down above those in use, the price per seat, the new monthly total, and what is charged or credited now. */
export function Demo() {
  return (
    <View class="gap-6">
      <SeatAdjust seats={25} used={18} price={12} currency="USD" />
      <SeatAdjust seats={10} used={10} price={30} currency="USD" variant="spin" />
    </View>
  );
}
