import { View } from "nsh";
import { OrderTypeSelector } from "ely/finance";

/** 0382 OrderTypeSelector: order types as cards with what each does; the arrows move the choice. */
export function Demo() {
  return (
    <View class="gap-6">
      <OrderTypeSelector />
      <OrderTypeSelector value={2} variant="list" size="small" />
      <OrderTypeSelector value={1} variant="deposit" />
    </View>
  );
}
