import { View } from "nsh";
import { LowBalanceBanner } from "ely/banking";

/** 0488 LowBalanceBanner: a banner once the balance falls under the alert line, a celled bar of how close it sits, a transfer one press away. */
export function Demo() {
  return (
    <View class="gap-6">
      <LowBalanceBanner balance={42.1} threshold={100} currency="USD" />
      <LowBalanceBanner balance={42.1} threshold={100} currency="USD" variant="info" />
    </View>
  );
}
