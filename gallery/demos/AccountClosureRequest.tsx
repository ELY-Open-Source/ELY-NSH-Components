import { View } from "nsh";
import { AccountClosureRequest } from "ely/banking";
import { sample } from "../samples/banking";

/** 0588 AccountClosureRequest: closing a bank account: which one, why, where its balance goes, a warning of what stops, signed to request it. */
export function Demo() {
  return (
    <View class="gap-6">
      <AccountClosureRequest accounts={sample.account_names} destinations={sample.closure_destinations} />
      <AccountClosureRequest accounts={sample.account_names} destinations={sample.closure_destinations} variant="bare" />
    </View>
  );
}
