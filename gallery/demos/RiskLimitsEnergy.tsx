import { View } from "nsh";
import { RiskLimitsEnergy } from "ely/energy";
import { sample } from "../samples/energy";

/** 2372 RiskLimitsEnergy: energy risk limits: each limit's use on a dial, and a lamp once any limit is breached. */
export function Demo() {
  return (
    <View class="gap-6">
      <RiskLimitsEnergy limits={sample.risk_limits} used={[62, 81, 44, 93]} />
      <RiskLimitsEnergy limits={sample.risk_limits} used={[71, 104, 58, 88]} variant="meter" />
    </View>
  );
}
