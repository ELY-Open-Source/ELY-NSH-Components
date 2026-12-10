import { View } from "nsh";
import { ServerBrowser } from "ely/game";
import { sample } from "../samples/game";

/** 2136 ServerBrowser: finding a server: a search, filters such as not full and low ping, the servers with map, players and ping, and keys to refresh and join. */
export function Demo() {
  return (
    <View class="gap-6">
      <ServerBrowser rows={sample.servers} />
      <ServerBrowser rows={sample.servers} variant="ledger" />
    </View>
  );
}
