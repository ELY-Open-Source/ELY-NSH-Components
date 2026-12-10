import { View } from "nsh";
import { ReceivingDock } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0724 ReceivingDock: the receiving dock: a lamp per door lit while a truck is at it, and the trucks due as a table; one picked is sent to a free door. */
export function Demo() {
  return (
    <View class="gap-6">
      <ReceivingDock doors={sample.doors} busy={[0, 2]} rows={sample.inbound} />
      <ReceivingDock doors={sample.doors} busy={[0, 2]} rows={sample.inbound} variant="accent" />
    </View>
  );
}
