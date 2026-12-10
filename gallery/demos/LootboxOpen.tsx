import { View } from "nsh";
import { LootboxOpen } from "ely/game";
import { sample } from "../samples/game";

/** 2152 LootboxOpen: opening a crate: the sealed crate with an open key, then the item inside revealed with its rarity, and a key to open another. */
export function Demo() {
  return (
    <View class="gap-6">
      <LootboxOpen crateArt={sample.art} item={sample.items[0]} picture={sample.item_icons[0]} rarity={4} left={3} />
      <LootboxOpen crateArt={sample.art} item={sample.items[2]} picture={sample.item_icons[2]} rarity={1} left={1} variant="ruler" />
    </View>
  );
}
