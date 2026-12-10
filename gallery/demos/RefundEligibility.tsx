import { View } from "nsh";
import { RefundEligibility } from "ely/game";
import { sample } from "../samples/game";

/** 2163 RefundEligibility: whether a purchase can be refunded: when it was bought, how long it was played, the window left, a verdict, a reason to pick, and a key to ask. */
export function Demo() {
  return (
    <View class="gap-6">
      <RefundEligibility item={sample.store_items[0]} bought="2026-12-02" played={0.8} days={8} />
      <RefundEligibility item={sample.store_items[1]} bought="2026-10-11" played={14.5} days={60} variant="cells" />
    </View>
  );
}
