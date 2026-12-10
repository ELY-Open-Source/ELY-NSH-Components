import { View } from "nsh";
import { DepositHold } from "ely/travel";
import { sample } from "../samples/travel";

/** 1781 DepositHold: the deposit held on the card: the amount and card on a stat plate, where the hold stands as stops, and why it is held. */
export function Demo() {
  return (
    <View class="gap-6">
      <DepositHold amount={sample.deposit_amount} card={sample.deposit_card} />
      <DepositHold amount={sample.deposit_amount} card={sample.deposit_card} stage={2} variant="numbered" />
    </View>
  );
}
