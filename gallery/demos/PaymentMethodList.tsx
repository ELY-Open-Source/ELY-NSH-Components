import { View } from "nsh";
import { PaymentMethodList } from "ely/banking";
import { sample } from "../samples/banking";

/** 0533 PaymentMethodList: the saved ways to pay: one marked default, one removed after a confirm, a new one added. */
export function Demo() {
  return (
    <View class="gap-6">
      <PaymentMethodList methods={sample.methods} />
      <PaymentMethodList methods={sample.methods} value={1} variant="quiet" size="small" />
    </View>
  );
}
