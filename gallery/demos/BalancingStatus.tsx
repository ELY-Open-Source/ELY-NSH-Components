import { View } from "nsh";
import { BalancingStatus } from "ely/energy";
import { sample } from "../samples/energy";

/** 2355 BalancingStatus: cell balancing: the spread between the highest and lowest cell, a switch for automatic balancing, a lamp while it runs, and the spread in each module. */
export function Demo() {
  return (
    <View class="gap-6">
      <BalancingStatus spread="38" running={true} checked={true} modules={sample.modules} spreads={[12, 38, 9, 21]} />
      <BalancingStatus spread="11" checked={false} modules={sample.modules} spreads={[8, 11, 6, 10]} variant="lcd" />
    </View>
  );
}
