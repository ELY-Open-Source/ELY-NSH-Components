import { View } from "nsh";
import { PreMarketPanel } from "ely/finance";
import { sample } from "../samples/finance";

/** 0379 PreMarketPanel: extended-hours trading: the session picked on a switch, its price and change on a stat card and its volume beside. */
export function Demo() {
  return (
    <View class="gap-6">
      <PreMarketPanel sessions={sample.extended} trends={[[189.3, 189.6, 189.9, 190.1], [189.3, 189.0, 188.8, 188.7]]} />
      <PreMarketPanel sessions={sample.extended} trends={[[189.3, 189.6, 189.9, 190.1], [189.3, 189.0, 188.8, 188.7]]} value={1} variant="ink" />
    </View>
  );
}
