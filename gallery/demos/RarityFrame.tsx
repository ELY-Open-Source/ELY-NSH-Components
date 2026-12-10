import { View } from "nsh";
import { RarityFrame } from "ely/game";
import { sample } from "../samples/game";

/** 2113 RarityFrame: an item's picture inside a drafting frame tagged with its rarity, the rarest ones marked with a vermilion badge. */
export function Demo() {
  return (
    <View class="gap-6">
      <RarityFrame src={sample.item_icons[0]} name={sample.items[0]} rarity={4} />
      <RarityFrame src={sample.item_icons[1]} name={sample.items[1]} rarity={1} variant="ruler" />
    </View>
  );
}
