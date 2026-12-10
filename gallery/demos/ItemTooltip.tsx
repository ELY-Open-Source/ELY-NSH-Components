import { View } from "nsh";
import { ItemTooltip } from "ely/game";
import { sample } from "../samples/game";

/** 2111 ItemTooltip: an item's details on hover: its name, rarity and kind, what the lore says, and its stats as readouts. */
export function Demo() {
  return (
    <View class="gap-6">
      <ItemTooltip name={sample.items[0]} kind={sample.item_kinds[0]} lore={sample.item_lore[0]} stats={sample.item_stats} names={sample.stat_names} />
      <ItemTooltip name={sample.items[2]} kind={sample.item_kinds[1]} lore={sample.item_lore[1]} stats={sample.item_stats} names={sample.stat_names} variant="compact" />
    </View>
  );
}
