import { View } from "nsh";
import { PayeePicker } from "ely/banking";
import { sample } from "../samples/banking";

/** 0495 PayeePicker: saved payees with their bank under each name, found by typing; a new payee one key below. */
export function Demo() {
  return (
    <View class="gap-6">
      <PayeePicker names={sample.payees} banks={sample.payee_banks} />
      <PayeePicker names={sample.payees} banks={sample.payee_banks} variant="index" size="small" />
    </View>
  );
}
