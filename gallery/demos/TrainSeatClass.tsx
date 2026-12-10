import { View } from "nsh";
import { TrainSeatClass } from "ely/travel";
import { sample } from "../samples/travel";

/** 1799 TrainSeatClass: the class to travel in: a segment per class, what the chosen class includes as an index, and what it costs. */
export function Demo() {
  return (
    <View class="gap-6">
      <TrainSeatClass classes={sample.seat_classes} perks={sample.class_perks} fares={sample.class_fares} />
      <TrainSeatClass classes={sample.seat_classes} perks={sample.class_perks} fares={sample.class_fares} value={1} variant="solid" />
    </View>
  );
}
