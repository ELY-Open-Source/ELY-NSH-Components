import { View } from "nsh";
import { Paywall } from "ely/media";
import { sample } from "../samples/media";

/** 1971 Paywall: where a story stops for readers without a plan: the free stories left this month, what a plan gives, the subscribe key and a sign-in link. */
export function Demo() {
  return (
    <View class="gap-6">
      <Paywall left={2} benefits={sample.benefits} price={sample.price} />
      <Paywall left={0} benefits={sample.benefits} price={sample.price} variant="inline" />
    </View>
  );
}
