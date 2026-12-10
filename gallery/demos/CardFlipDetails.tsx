import { View } from "nsh";
import { CardFlipDetails } from "ely/banking";
import { sample } from "../samples/banking";

/** 0514 CardFlipDetails: a card's face turned to its back by a held key: the full number, expiry and security code, copyable, hidden again with one press. */
export function Demo() {
  return (
    <View class="gap-6">
      <CardFlipDetails number={sample.card_number} expiry="09/29" code="731" />
      <CardFlipDetails number={sample.card_number} expiry="09/29" code="731" variant="ink" />
    </View>
  );
}
