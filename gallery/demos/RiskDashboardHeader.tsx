import { View } from "nsh";
import { RiskDashboardHeader } from "ely/finance";
import { sample } from "../samples/finance";

/** 0437 RiskDashboardHeader: the book's risk at a glance: VaR, gross, net, leverage and margin used in a strip, the level on a badge and the limits lamp. */
export function Demo() {
  return (
    <View class="gap-6">
      <RiskDashboardHeader figures={sample.risk_figures} level={1} />
      <RiskDashboardHeader figures={sample.risk_figures} level={2} breached variant="ink" />
    </View>
  );
}
