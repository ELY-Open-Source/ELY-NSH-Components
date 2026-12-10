import { View } from "nsh";
import { SteamBalance } from "ely/industry";
import { sample } from "../samples/industry";

/** 2280 SteamBalance: the steam balance: steam flowing from boilers through the headers to the users and vents, the header pressure, and steam made, used and vented. */
export function Demo() {
  return (
    <View class="gap-6">
      <SteamBalance nodes={sample.steam_nodes} links={sample.steam_links} pressure="41.8" figures={sample.steam_figures} />
      <SteamBalance nodes={sample.steam_nodes} links={sample.steam_links} pressure="40.2" figures={sample.steam_figures} variant="ruled" />
    </View>
  );
}
