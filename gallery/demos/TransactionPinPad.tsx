import { View } from "nsh";
import { TransactionPinPad } from "ely/banking";

/** 0578 TransactionPinPad: a transaction PIN keyed on a pad that can scramble its digits, each digit filling a masked cell, sent once full. */
export function Demo() {
  return (
    <View class="gap-6">
      <TransactionPinPad length={6} />
      <TransactionPinPad length={4} variant="scrambled" size="large" />
    </View>
  );
}
