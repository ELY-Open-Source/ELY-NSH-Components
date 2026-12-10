import { signal, View } from "nsh";
import { OrderCancelDialog } from "ely/commerce";
import { Button } from "ely/ui";
import { sample } from "../samples/commerce";

/** 0661 OrderCancelDialog: cancelling an order in a dialog: the reason picked, what happens to the payment, and a cancel that asks again in place before it goes. */
export function Demo() {
  const open = signal(false);
  return (
    <View class="gap-4">
      <Button label={sample.cancel_open} onPress={() => open.set(true)} />
      <OrderCancelDialog open={open()} order={sample.order_number} onCancel={() => open.set(false)} onClose={() => open.set(false)} />
    </View>
  );
}
