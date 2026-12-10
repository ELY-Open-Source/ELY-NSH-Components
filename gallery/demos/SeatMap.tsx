import { View } from "nsh";
import { SeatMap } from "ely/travel";
import { sample } from "../samples/travel";

/** 1789 SeatMap: choosing a seat: the rows of the cabin as keys, taken seats grayed, the user's seat lit, a key to the marks, and the seat chosen named. */
export function Demo() {
  return (
    <View class="gap-6">
      <SeatMap rows={6} taken={sample.taken_seats} value={sample.my_seat} />
      <SeatMap rows={4} taken={sample.taken_seats} variant="ink" />
    </View>
  );
}
