import { View } from "nsh";
import { IntradayTrading } from "ely/energy";
import { sample } from "../samples/energy";

/** 2358 IntradayTrading: intraday trading: the order book for a contract, and an order to place with side, volume and price. */
export function Demo() {
  return (
    <View class="gap-6">
      <IntradayTrading contract={sample.contract} book={sample.order_book} />
      <IntradayTrading contract={sample.contract} book={sample.order_book} variant="solid" />
    </View>
  );
}
