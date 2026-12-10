import { View } from "nsh";
import { KlinePanel } from "ely/finance";
import { sample } from "../samples/finance";

/** 0369 KlinePanel: candles over volume bars, the interval on a segmented switch and the legend toggling series. */
export function Demo() {
  return (
    <View class="gap-6">
      <KlinePanel candles={[[187, 189, 186.5, 188.6], [188.6, 190.1, 188.2, 189.9], [189.9, 190.4, 188.8, 189.1], [189.1, 189.6, 187.9, 188.2], [188.2, 189.8, 188.0, 189.34]]} volume={[12, 18, 9, 14, 16]} ticks={sample.bar_ticks} />
      <KlinePanel candles={[[187, 189, 186.5, 188.6], [188.6, 190.1, 188.2, 189.9], [189.9, 190.4, 188.8, 189.1]]} volume={[12, 18, 9]} ticks={sample.bar_ticks} value={3} variant="ohlc" />
    </View>
  );
}
