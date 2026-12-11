import { View } from "nsh";
import { DayAheadBids } from "ely/energy";
import { sample } from "../samples/energy";

/** 2357 DayAheadBids: day-ahead bids: the time left to gate closure, the volume and price bid for each hour in a table to edit, and a key to submit. */
export function Demo() {
  return (
    <View class="gap-6">
      <DayAheadBids closes={1765364400000} hours={sample.delivery_hours} bids={sample.da_bids} />
      <DayAheadBids closes={1765364400000} hours={sample.delivery_hours} bids={sample.da_bids} variant="sheet" />
    </View>
  );
}
