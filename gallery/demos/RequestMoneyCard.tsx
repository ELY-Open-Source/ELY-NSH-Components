import { View } from "nsh";
import { RequestMoneyCard } from "ely/banking";
import { sample } from "../samples/banking";

/** 0503 RequestMoneyCard: asking someone for money: their avatar on a card, the amount and what it is for, sent with the card's key. */
export function Demo() {
  return (
    <View class="gap-6">
      <RequestMoneyCard name={sample.request_name} />
      <RequestMoneyCard name={sample.request_name} variant="rail" size="small" />
    </View>
  );
}
