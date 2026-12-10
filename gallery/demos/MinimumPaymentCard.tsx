import { View } from "nsh";
import { MinimumPaymentCard } from "ely/banking";

/** 0525 MinimumPaymentCard: paying a card bill: the minimum, the full statement or another amount as cards, a countdown to the due date, then pay. */
export function Demo() {
  return (
    <View class="gap-6">
      <MinimumPaymentCard minimum={35} statement={812.4} due={Date.now() + 432000000} currency="USD" />
      <MinimumPaymentCard minimum={35} statement={812.4} due={Date.now() + 86400000} currency="USD" variant="inline" />
    </View>
  );
}
