import { View } from "nsh";
import { RefundStatusCard } from "ely/banking";
import { sample } from "../samples/banking";

/** 0542 RefundStatusCard: a refund on its way back: the amount, its stop from asked to returned, and when it lands tagged on the card. */
export function Demo() {
  return (
    <View class="gap-6">
      <RefundStatusCard amount={89.99} currency="USD" value={2} expected={sample.refund_expected} />
      <RefundStatusCard amount={89.99} currency="USD" value={1} expected={sample.refund_expected} variant="numbered" />
    </View>
  );
}
