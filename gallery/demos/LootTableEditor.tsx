import { View } from "nsh";
import { LootTableEditor } from "ely/game";
import { sample } from "../samples/game";

/** 2175 LootTableEditor: what a foe drops: each item's weight and amounts edited in a table, the chance of each drawn as a donut, and the rolls it takes on average to see the rarest. */
export function Demo() {
  return (
    <View class="gap-6">
      <LootTableEditor rows={sample.loot_rows} />
      <LootTableEditor rows={sample.loot_rows} variant="pie" />
    </View>
  );
}
