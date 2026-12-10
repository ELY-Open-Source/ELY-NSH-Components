import { View } from "nsh";
import { DcaPlanForm } from "ely/finance";
import { sample } from "../samples/finance";

/** 0398 DcaPlanForm: a recurring buy: amount, frequency and start date set, the contributions over the next year drawn as bars. */
export function Demo() {
  return (
    <View class="gap-6">
      <DcaPlanForm symbol={sample.fund} amount={250} />
      <DcaPlanForm symbol={sample.fund} amount={0} variant="bare" size="small" />
    </View>
  );
}
