import { View } from "nsh";
import { PaidPostLock } from "ely/media";
import { sample } from "../samples/media";

/** 2037 PaidPostLock: a post behind a paywall: its first lines, then hatched placeholder lines where the rest would be, the price and an unlock key. */
export function Demo() {
  return (
    <View class="gap-6">
      <PaidPostLock title={sample.paid_title} teaser={sample.teaser} price="$3.00" />
      <PaidPostLock title={sample.paid_title} teaser={sample.teaser} price="$3.00" variant="card" />
    </View>
  );
}
