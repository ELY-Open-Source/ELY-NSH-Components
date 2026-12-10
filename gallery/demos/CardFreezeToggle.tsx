import { View } from "nsh";
import { CardFreezeToggle } from "ely/banking";
import { sample } from "../samples/banking";

/** 0515 CardFreezeToggle: freezing a card on a rocker: a lamp while it is frozen and a note of what a frozen card still does. */
export function Demo() {
  return (
    <View class="gap-6">
      <CardFreezeToggle card={sample.card_name} />
      <CardFreezeToggle card={sample.card_name} frozen={true} variant="ink" size="large" />
    </View>
  );
}
