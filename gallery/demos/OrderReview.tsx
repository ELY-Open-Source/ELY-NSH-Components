import { View } from "nsh";
import { OrderReview } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0638 OrderReview: the last look before paying: the lines as a table, where it ships and how it is paid each with an edit link, the total and a place-order key. */
export function Demo() {
  return (
    <View class="gap-6">
      <OrderReview rows={sample.order_rows} address={sample.address} payment={sample.payment} total={483.14} currency="USD" />
      <OrderReview rows={sample.order_rows} address={sample.address} payment={sample.payment} total={483.14} currency="USD" loading={true} variant="striped" />
    </View>
  );
}
