import { View } from "nsh";
import { CashOnDeliveryPanel } from "ely/logistics";

/** 0786 CashOnDeliveryPanel: collecting payment at the door: the amount due, cash or card picked, cash tendered and the change worked out, collected once enough is given. */
export function Demo() {
  return (
    <View class="gap-6">
      <CashOnDeliveryPanel due={42.5} currency="NOK" />
      <CashOnDeliveryPanel due={318} currency="NOK" variant="solid" />
    </View>
  );
}
