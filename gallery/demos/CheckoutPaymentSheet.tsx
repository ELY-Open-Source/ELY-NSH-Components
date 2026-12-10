import { signal, View } from "nsh";
import { CheckoutPaymentSheet } from "ely/banking";
import { Button } from "ely/ui";
import { sample } from "../samples/banking";

/** 0532 CheckoutPaymentSheet: the checkout sheet: the order's subtotal, tax and total, the method picked as cards, paid with a key that shows it is working. */
export function Demo() {
  const open = signal(false);
  return (
    <View class="gap-4">
      <Button label={sample.checkout_open} onPress={() => open.set(true)} />
      <CheckoutPaymentSheet open={open()} lines={sample.checkout_lines} methods={sample.methods} details={sample.method_details} onPay={() => open.set(false)} onClose={() => open.set(false)} />
    </View>
  );
}
