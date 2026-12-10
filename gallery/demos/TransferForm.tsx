import { View } from "nsh";
import { TransferForm } from "ely/banking";
import { sample } from "../samples/banking";

/** 0494 TransferForm: sending money: the account it leaves, the payee, the amount checked against what is available, a note and when it goes. */
export function Demo() {
  return (
    <View class="gap-6">
      <TransferForm accounts={sample.account_names} payees={sample.payees} available={7980.12} />
      <TransferForm accounts={sample.account_names} payees={sample.payees} available={7980.12} variant="bare" size="small" />
    </View>
  );
}
