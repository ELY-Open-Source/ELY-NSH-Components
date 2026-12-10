import { View } from "nsh";
import { SubAccountList } from "ely/banking";
import { sample } from "../samples/banking";

/** 0492 SubAccountList: an account and the pockets under it as an outline with balances; a pocket is opened by its row, a new one added below. */
export function Demo() {
  return (
    <View class="gap-6">
      <SubAccountList rows={sample.sub_accounts} depths={[0, 1, 1, 1, 0, 1]} />
      <SubAccountList rows={sample.sub_accounts} depths={[0, 1, 1, 1, 0, 1]} variant="outline" />
    </View>
  );
}
