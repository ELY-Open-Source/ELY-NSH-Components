import { View } from "nsh";
import { GiftSubscription } from "ely/media";
import { sample } from "../samples/media";

/** 2039 GiftSubscription: giving a membership: who it is for, how many months, a note, the total, and a send key. */
export function Demo() {
  return (
    <View class="gap-6">
      <GiftSubscription creator={sample.creators[0]} monthly={4.99} currency="$" />
      <GiftSubscription creator={sample.creators[1]} monthly={2.5} currency="€" variant="bare" />
    </View>
  );
}
