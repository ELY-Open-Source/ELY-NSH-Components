import { View } from "nsh";
import { SplitBillPanel } from "ely/banking";
import { sample } from "../samples/banking";

/** 0504 SplitBillPanel: a bill shared out: evenly, or by a slider per person in percent, each share read back in a table before the requests go. */
export function Demo() {
  return (
    <View class="gap-6">
      <SplitBillPanel total={186.4} names={sample.split_names} currency="USD" />
      <SplitBillPanel total={186.4} names={sample.split_names} currency="USD" variant="inset" />
    </View>
  );
}
