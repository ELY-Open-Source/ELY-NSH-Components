import { View } from "nsh";
import { YardMap } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0770 YardMap: the yard's parking slots as a grid of cards, each with the trailer parked in it or free, a slot picked to move a trailer there. */
export function Demo() {
  return (
    <View class="gap-6">
      <YardMap slots={sample.yard_slots} trailers={sample.yard_trailers} />
      <YardMap slots={sample.yard_slots} trailers={sample.yard_trailers} variant="masonry" />
    </View>
  );
}
