import { View } from "nsh";
import { PersonalizedFeed } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0624 PersonalizedFeed: products picked for this shopper, tabbed for you, new and deals, each with why it was picked, loading more at the foot. */
export function Demo() {
  return (
    <View class="gap-6">
      <PersonalizedFeed names={sample.products} reasons={sample.reasons} />
      <PersonalizedFeed names={sample.products} reasons={sample.reasons} loading={true} variant="plain" />
    </View>
  );
}
