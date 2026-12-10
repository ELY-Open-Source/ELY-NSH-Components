import { View } from "nsh";
import { KillFeed } from "ely/game";
import { sample } from "../samples/game";

/** 2085 KillFeed: who took down whom, newest on top, each line with the two players, the weapon, and the player's own lines marked. */
export function Demo() {
  return (
    <View class="gap-6">
      <KillFeed lines={sample.kills} me={sample.players[0]} />
      <KillFeed lines={sample.kills} me={sample.players[2]} variant="bubbles" />
    </View>
  );
}
