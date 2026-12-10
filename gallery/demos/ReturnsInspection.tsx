import { View } from "nsh";
import { ReturnsInspection } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0737 ReturnsInspection: inspecting a return: the item's photo, its condition and what happens to it picked from options, a note, and the verdict recorded. */
export function Demo() {
  return (
    <View class="gap-6">
      <ReturnsInspection photo={sample.photos[2]} item={sample.skus[0]} />
      <ReturnsInspection photo={sample.photos[3]} item={sample.skus[1]} variant="card" />
    </View>
  );
}
