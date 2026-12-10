import { View } from "nsh";
import { OrderTicket } from "ely/finance";
import { sample } from "../samples/finance";

/** 0380 OrderTicket: an order in one sheet: side, type, quantity, limit price and time in force, the estimated cost against buying power before it is sent. */
export function Demo() {
  return (
    <View class="gap-6">
      <OrderTicket symbol={sample.symbol} price={189.34} power={25000} />
      <OrderTicket symbol={sample.symbol} price={189.34} power={1500} variant="bare" size="small" />
    </View>
  );
}
