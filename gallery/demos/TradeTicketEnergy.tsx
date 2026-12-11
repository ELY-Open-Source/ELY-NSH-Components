import { View } from "nsh";
import { TradeTicketEnergy } from "ely/energy";
import { sample } from "../samples/energy";

/** 2370 TradeTicketEnergy: an energy trade ticket: the product, buy or sell, volume, price and delivery date, and a key to book the trade. */
export function Demo() {
  return (
    <View class="gap-6">
      <TradeTicketEnergy products={sample.products} />
      <TradeTicketEnergy products={sample.products} variant="bare" />
    </View>
  );
}
