import { View } from "nsh";
import { TradeWindow } from "ely/game";
import { sample } from "../samples/game";

/** 2161 TradeWindow: trading with another player: what each side puts up with coin added, a lock on each side, and the trade going through once both have accepted. */
export function Demo() {
  return (
    <View class="gap-6">
      <TradeWindow partner={sample.players[1]} mine={sample.items.slice(0, 2)} theirs={sample.items.slice(3, 5)} theirCoin={250} />
      <TradeWindow partner={sample.players[2]} mine={sample.items.slice(1, 2)} theirs={sample.items.slice(4, 7)} theirCoin={0} locked variant="inset" />
    </View>
  );
}
