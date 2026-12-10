import { View } from "nsh";
import { OverdueNotice } from "ely/banking";

/** 0564 OverdueNotice: a payment overdue: the days late in a segment window beside the amount, the late fee in a red alert, paid now or moved to a plan. */
export function Demo() {
  return (
    <View class="gap-6">
      <OverdueNotice days={12} amount={412.6} fee="$25.00" currency="USD" />
      <OverdueNotice days={3} amount={412.6} fee="$25.00" currency="USD" variant="inset" />
    </View>
  );
}
