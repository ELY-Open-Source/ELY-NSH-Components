import { View } from "nsh";
import { ChargeDischargePlan } from "ely/energy";
import { sample } from "../samples/energy";

/** 2343 ChargeDischargePlan: the charge and discharge plan: the power planned each hour in bars, and a table to edit it, charge below zero. */
export function Demo() {
  return (
    <View class="gap-6">
      <ChargeDischargePlan hours={sample.plan_hours} power={[-1200, -1200, -800, 0, 900, 1500, 1500, 600]} />
      <ChargeDischargePlan hours={sample.plan_hours} power={[-600, -900, -900, -300, 0, 800, 1200, 1000]} variant="sheet" />
    </View>
  );
}
