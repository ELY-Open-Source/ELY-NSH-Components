import { View } from "nsh";
import { CryptoTicker } from "ely/finance";
import { sample } from "../samples/finance";

/** 0377 CryptoTicker: a coin's price with its 24-hour change and sparkline on a stat card, the trading pair on a badge and the feed lamp. */
export function Demo() {
  return (
    <View class="gap-6">
      <CryptoTicker pair={sample.coin_pair} price={sample.coin_price} change={sample.coin_up} trend={[64.1, 65.0, 64.6, 66.2, 66.9, 67.21]} live />
      <CryptoTicker pair={sample.coin_pair} price={sample.coin_price} change={sample.coin_down} trend={[69.4, 68.7, 68.9, 67.8, 67.21]} variant="ink" />
    </View>
  );
}
