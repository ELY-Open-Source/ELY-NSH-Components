import { View } from "nsh";
import { GachaResults } from "ely/game";
import { sample } from "../samples/game";

/** 2154 GachaResults: what a summon brought: each result in a frame tagged with its rarity, the new ones marked, and keys to skip the reveal or summon again. */
export function Demo() {
  return (
    <View class="gap-6">
      <GachaResults names={sample.gacha_names} pictures={sample.item_icons} rarities={[2, 0, 4, 1, 0, 3, 0, 1, 0, 2]} fresh={[2, 5]} />
      <GachaResults names={sample.gacha_names.slice(0, 5)} pictures={sample.item_icons} rarities={[0, 1, 0, 3, 0]} fresh={[3]} variant="ruler" />
    </View>
  );
}
