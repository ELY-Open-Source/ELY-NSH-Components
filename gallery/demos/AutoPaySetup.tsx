import { View } from "nsh";
import { AutoPaySetup } from "ely/banking";
import { sample } from "../samples/banking";

/** 0565 AutoPaySetup: paying a loan or card automatically: switched on, how much, from which account and on which day of the month on a wheel. */
export function Demo() {
  return (
    <View class="gap-6">
      <AutoPaySetup accounts={sample.account_names} />
      <AutoPaySetup accounts={sample.account_names} variant="flat" size="small" />
    </View>
  );
}
