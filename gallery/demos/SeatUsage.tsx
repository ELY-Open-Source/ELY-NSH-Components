import { View } from "nsh";
import { SeatUsage } from "ely/saas";
import { sample } from "../samples/saas";

/** 1090 SeatUsage: how many paid seats are taken: a gauge of seats in use against the total, the counts of assigned, pending and free seats, and the pending invites. */
export function Demo() {
  return (
    <View class="gap-6">
      <SeatUsage used={18} total={25} pending={sample.emails} />
      <SeatUsage used={24} total={25} pending={[]} variant="meter" />
    </View>
  );
}
