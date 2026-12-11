import { View } from "nsh";
import { HseDashboard } from "ely/energy";
import { sample } from "../samples/energy";

/** 2412 HseDashboard: health, safety and environment: the injury rates, days since a lost-time injury, incidents by type, and the open actions, each to open. */
export function Demo() {
  return (
    <View class="gap-6">
      <HseDashboard rates={sample.hse_rates} days={214} kinds={sample.incident_kinds} incidents={[3, 7, 12, 2, 1]} actions={sample.hse_actions} />
      <HseDashboard rates={sample.hse_rates} days={9} kinds={sample.incident_kinds} incidents={[5, 9, 14, 4, 2]} actions={sample.hse_actions} variant="ink" />
    </View>
  );
}
