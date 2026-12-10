import { View } from "nsh";
import { CancellationPolicy } from "ely/travel";
import { sample } from "../samples/travel";

/** 1802 CancellationPolicy: what cancelling costs: each deadline with the refund before it, how much comes back if cancelled now on a ring, and a cancel that asks first. */
export function Demo() {
  return (
    <View class="gap-6">
      <CancellationPolicy deadlines={sample.cancel_deadlines} refunds={sample.cancel_refunds} now={50} />
      <CancellationPolicy deadlines={sample.cancel_deadlines} refunds={sample.cancel_refunds} now={0} variant="cells" />
    </View>
  );
}
