import { View } from "nsh";
import { ReplaceCardForm } from "ely/banking";
import { sample } from "../samples/banking";

/** 0521 ReplaceCardForm: a replacement card: why, the address it goes to, how fast it ships and at what fee, with a note that a lost or stolen card stops now. */
export function Demo() {
  return (
    <View class="gap-6">
      <ReplaceCardForm address={sample.address} />
      <ReplaceCardForm address={sample.address} variant="bare" size="small" />
    </View>
  );
}
