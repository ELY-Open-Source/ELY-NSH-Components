import { View } from "nsh";
import { ExchangeRateCard } from "ely/banking";

/** 0491 ExchangeRateCard: a currency pair's rate in a window with its recent trace; an amount typed in shows what it buys at that rate. */
export function Demo() {
  return (
    <View class="gap-6">
      <ExchangeRateCard base="USD" quote="EUR" rate={0.9213} trend={[0.918, 0.921, 0.919, 0.924, 0.9213]} />
      <ExchangeRateCard base="GBP" quote="JPY" rate={191.42} trend={[189.8, 190.6, 192.1, 191.42]} variant="frame" />
    </View>
  );
}
