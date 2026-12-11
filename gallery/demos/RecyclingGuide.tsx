import { View } from "nsh";
import { RecyclingGuide } from "ely/gov";
import { sample } from "../samples/gov";

/** 2510 RecyclingGuide: which bin to use: a field to look an item up, the four bins as tabs with how many items each takes, and the matching items. */
export function Demo() {
  return (
    <View class="gap-6">
      <RecyclingGuide items={sample.waste_items} bins={[0, 0, 1, 1, 2, 2, 3, 3]} notes={sample.waste_notes} />
      <RecyclingGuide items={sample.waste_items} bins={[0, 0, 1, 1, 2, 2, 3, 3]} notes={sample.waste_notes} variant="index" />
    </View>
  );
}
