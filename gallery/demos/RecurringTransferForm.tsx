import { View } from "nsh";
import { RecurringTransferForm } from "ely/banking";
import { sample } from "../samples/banking";

/** 0500 RecurringTransferForm: a standing order: the payee and amount, how often as cards, the first date and how many times it runs. */
export function Demo() {
  return (
    <View class="gap-6">
      <RecurringTransferForm payees={sample.payees} />
      <RecurringTransferForm payees={sample.payees} variant="bare" size="small" />
    </View>
  );
}
