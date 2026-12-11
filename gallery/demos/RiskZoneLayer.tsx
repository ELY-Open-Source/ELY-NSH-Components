import { View } from "nsh";
import { RiskZoneLayer } from "ely/gov";
import { sample } from "../samples/gov";

/** 2457 RiskZoneLayer: the risk zones: the risk level to show, the zones at that level in a table, and how the people at risk split by level. */
export function Demo() {
  return (
    <View class="gap-6">
      <RiskZoneLayer zones={sample.risk_zones} levels={[3, 2, 1, 0, 2]} kinds={sample.hazards} people={[1200, 3400, 800, 5000, 2100]} />
      <RiskZoneLayer zones={sample.risk_zones} levels={[3, 2, 1, 0, 2]} kinds={sample.hazards} people={[1200, 3400, 800, 5000, 2100]} variant="donut" />
    </View>
  );
}
