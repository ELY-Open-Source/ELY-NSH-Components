import { View } from "nsh";
import { RefundRequestForm } from "ely/banking";
import { sample } from "../samples/banking";

/** 0541 RefundRequestForm: asking for a refund: the items ticked, the reason, where the money goes back to as cards, and a note. */
export function Demo() {
  return (
    <View class="gap-6">
      <RefundRequestForm items={sample.order_items} prices={sample.order_prices} />
      <RefundRequestForm items={sample.order_items} prices={sample.order_prices} variant="bare" />
    </View>
  );
}
