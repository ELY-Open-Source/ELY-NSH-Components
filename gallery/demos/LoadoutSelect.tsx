import { View } from "nsh";
import { LoadoutSelect } from "ely/game";
import { sample } from "../samples/game";

/** 2135 LoadoutSelect: the gear to take in: a tab for each slot, the choices for that slot as cards with what they do, the chosen one's damage, range and handling compared on bars, and an equip key. */
export function Demo() {
  return (
    <View class="gap-6">
      <LoadoutSelect choices={sample.loadout} notes={sample.loadout_notes} stats={sample.loadout_stats} />
      <LoadoutSelect choices={sample.loadout} notes={sample.loadout_notes} stats={sample.loadout_stats} variant="folder" />
    </View>
  );
}
