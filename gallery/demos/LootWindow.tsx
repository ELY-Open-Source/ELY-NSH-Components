import { View } from "nsh";
import { LootWindow } from "ely/game";
import { sample } from "../samples/game";

/** 2116 LootWindow: what a fallen foe or chest dropped: the items with their rarity to tick, a key to take the ticked ones and one to take everything. */
export function Demo() {
  return (
    <View class="gap-6">
      <LootWindow source={sample.loot_sources[0]} items={sample.loot} tiers={sample.loot_tiers} />
      <LootWindow source={sample.loot_sources[1]} items={sample.loot} tiers={sample.loot_tiers} variant="card" />
    </View>
  );
}
