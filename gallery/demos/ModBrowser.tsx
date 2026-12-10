import { View } from "nsh";
import { ModBrowser } from "ely/game";
import { sample } from "../samples/game";

/** 2183 ModBrowser: mods made by players: a search, the sort, the mods as cards with author and downloads, and a key to subscribe to the chosen one. */
export function Demo() {
  return (
    <View class="gap-6">
      <ModBrowser mods={sample.mods} meta={sample.mod_meta} />
      <ModBrowser mods={sample.mods} meta={sample.mod_meta} variant="masonry" />
    </View>
  );
}
