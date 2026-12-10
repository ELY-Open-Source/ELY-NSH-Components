import { View } from "nsh";
import { OrderBookLadder } from "ely/finance";

/** 0365 OrderBookLadder: bids and asks on a price ladder around the spread, the book's imbalance on an LED bar; a press picks a price. */
export function Demo() {
  return (
    <View class="gap-6">
      <OrderBookLadder bids={[[189.3, 400], [189.29, 900], [189.28, 1200], [189.27, 600]]} asks={[[189.31, 300], [189.32, 800], [189.33, 500], [189.34, 1500]]} decimals={2} />
      <OrderBookLadder bids={[[0.6521, 2e6], [0.652, 5e6]]} asks={[[0.6522, 1e6], [0.6523, 4e6]]} decimals={4} variant="outline" size="small" />
    </View>
  );
}
