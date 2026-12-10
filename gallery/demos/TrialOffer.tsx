import { View } from "nsh";
import { TrialOffer } from "ely/media";

/** 2048 TrialOffer: a free trial: how many days free, the price after it, what happens when it ends, the time left on the offer, and a start key. */
export function Demo() {
  return (
    <View class="gap-6">
      <TrialOffer days={14} price="$4.99 / month" ends={1797580800000} />
      <TrialOffer days={30} price="$49 / year" ends={1797580800000} variant="outline" />
    </View>
  );
}
