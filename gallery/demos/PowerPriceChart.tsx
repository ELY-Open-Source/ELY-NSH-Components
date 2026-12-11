import { View } from "nsh";
import { PowerPriceChart } from "ely/energy";
import { sample } from "../samples/energy";

/** 2356 PowerPriceChart: power prices: the average, low and high, and each day's open, high, low and close as candles. */
export function Demo() {
  return (
    <View class="gap-6">
      <PowerPriceChart summary={sample.price_summary} days={sample.weekdays} values={sample.price_candles} />
      <PowerPriceChart summary={sample.price_summary} days={sample.weekdays} values={sample.price_candles} variant="ohlc" />
    </View>
  );
}
