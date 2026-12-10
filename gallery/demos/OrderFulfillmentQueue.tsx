import { View } from "nsh";
import { OrderFulfillmentQueue } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0691 OrderFulfillmentQueue: orders waiting to go out as cards on a board, picked, packed and shipped, moved along a column at a time. */
export function Demo() {
  return (
    <View class="gap-6">
      <OrderFulfillmentQueue orders={sample.queue} stages={[0, 0, 1, 1, 2]} />
      <OrderFulfillmentQueue orders={sample.queue} stages={[0, 0, 1, 1, 2]} variant="lanes" />
    </View>
  );
}
