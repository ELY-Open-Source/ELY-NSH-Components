import { View } from "nsh";
import { LaneProfitability } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0816 LaneProfitability: which lanes make money: each lane plotted by volume against margin, and the lanes in a table sorted by the key picked from a menu. */
export function Demo() {
  return (
    <View class="gap-6">
      <LaneProfitability lanes={sample.lane_names} volumes={[120, 80, 310, 45, 66]} margins={[4, 11.5, 7.2, -3.1, 9.8]} revenue={[98000, 61000, 240000, 30000, 52000]} />
      <LaneProfitability lanes={sample.lane_names} volumes={[120, 80, 310, 45, 66]} margins={[4, 11.5, 7.2, -3.1, 9.8]} revenue={[98000, 61000, 240000, 30000, 52000]} variant="bubble" />
    </View>
  );
}
