import { View } from "nsh";
import { InventoryGrid } from "ely/game";
import { sample } from "../samples/game";

/** 2109 InventoryGrid: the bag as a grid of slots: each item's picture with how many there are, the slots used of the bag's room, and a sort order. */
export function Demo() {
  return (
    <View class="gap-6">
      <InventoryGrid names={sample.items} icons={sample.item_icons} counts={[1, 12, 3, 1, 40, 2, 1]} room={30} />
      <InventoryGrid names={sample.items} icons={sample.item_icons} counts={[1, 12, 3, 1, 40, 2, 1]} room={10} variant="film" />
    </View>
  );
}
