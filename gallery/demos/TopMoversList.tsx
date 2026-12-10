import { View } from "nsh";
import { TopMoversList } from "ely/finance";
import { sample } from "../samples/finance";

/** 0372 TopMoversList: the day's gainers, losers or most active as a ranked list, the board picked on a segmented switch. */
export function Demo() {
  return (
    <View class="gap-6">
      <TopMoversList boards={sample.movers} />
      <TopMoversList boards={sample.movers} value={1} variant="rows" size="small" />
    </View>
  );
}
