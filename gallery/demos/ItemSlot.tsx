import { View } from "nsh";
import { ItemSlot } from "ely/game";
import { sample } from "../samples/game";

/** 2110 ItemSlot: one slot: the item's picture in a frame, its stack count, its rarity, and an empty slot waiting to be filled. */
export function Demo() {
  return (
    <View class="gap-6">
      <ItemSlot name={sample.items[0]} icon={sample.item_icons[0]} count={1} rarity={3} />
      <ItemSlot name={sample.items[4]} icon={sample.item_icons[4]} count={40} rarity={0} variant="ruler" />
      <ItemSlot />
    </View>
  );
}
