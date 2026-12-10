import { View } from "nsh";
import { AccountClosureFlow } from "ely/finance";
import { sample } from "../samples/finance";

/** 0474 AccountClosureFlow: closing the account in three steps: why, where the assets go, then a held confirm; each step's fields swap in place. */
export function Demo() {
  return (
    <View class="gap-6">
      <AccountClosureFlow destinations={sample.closure_destinations} />
      <AccountClosureFlow destinations={sample.closure_destinations} variant="numbered" />
    </View>
  );
}
