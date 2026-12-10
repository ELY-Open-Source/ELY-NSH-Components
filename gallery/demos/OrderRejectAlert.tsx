import { View } from "nsh";
import { OrderRejectAlert } from "ely/finance";
import { sample } from "../samples/finance";

/** 0397 OrderRejectAlert: a rejected order as a danger alert with the broker's reason and code, editing the order one press away. */
export function Demo() {
  return (
    <View class="gap-6">
      <OrderRejectAlert reason={sample.reject_reason} code={sample.reject_code} />
      <OrderRejectAlert reason={sample.reject_soft} code={sample.reject_soft_code} variant="warning" />
    </View>
  );
}
