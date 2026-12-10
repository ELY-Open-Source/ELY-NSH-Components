import { View } from "nsh";
import { ResetPassword } from "ely/saas";

/** 1050 ResetPassword: choosing a new password: typed twice, each rule on a list that reads met or missing as it is typed, and a save key that waits for every rule. */
export function Demo() {
  return (
    <View class="gap-6">
      <ResetPassword min={8} />
      <ResetPassword min={12} variant="index" size="large" />
    </View>
  );
}
