import { View } from "nsh";
import { OrderPlacedConfirmation } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0644 OrderPlacedConfirmation: the order is in: a check, the order number in a window with a copy key, when it arrives and where the receipt went, then track or keep shopping. */
export function Demo() {
  return (
    <View class="gap-6">
      <OrderPlacedConfirmation order={sample.order_number} email={sample.email} arrives={sample.ship_windows[0]} />
      <OrderPlacedConfirmation order={sample.order_number} email={sample.email} arrives={sample.ship_windows[1]} variant="ink" />
    </View>
  );
}
