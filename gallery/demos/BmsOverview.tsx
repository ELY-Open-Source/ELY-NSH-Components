import { View } from "nsh";
import { BmsOverview } from "ely/energy";
import { sample } from "../samples/energy";

/** 2337 BmsOverview: the battery management system at a glance: the state of charge, the pack's voltage, current, power and hottest cell, and the active warnings. */
export function Demo() {
  return (
    <View class="gap-6">
      <BmsOverview soc={0.62} charging={true} readings={sample.bms_readings} warnings={sample.bms_warnings} />
      <BmsOverview soc={0.18} readings={sample.bms_readings} warnings={[]} variant="bar" />
    </View>
  );
}
