import { View } from "nsh";
import { AccountTypeChooser } from "ely/banking";
import { sample } from "../samples/banking";

/** 0575 AccountTypeChooser: choosing an account: the types on a segmented strip with their monthly fee, the chosen one's features listed, then continue. */
export function Demo() {
  return (
    <View class="gap-6">
      <AccountTypeChooser types={sample.account_types} fees={sample.account_fees} features={sample.account_features} />
      <AccountTypeChooser types={sample.account_types} fees={sample.account_fees} features={sample.account_features} variant="open" />
    </View>
  );
}
