import { View } from "nsh";
import { EnergyAudit } from "ely/energy";
import { sample } from "../samples/energy";

/** 2385 EnergyAudit: a home energy audit: how the home scores in each area against similar homes, the fixes with their savings, and a key to book a visit. */
export function Demo() {
  return (
    <View class="gap-6">
      <EnergyAudit scores={sample.audit_scores} fixes={sample.audit_fixes} savings={sample.audit_savings} />
      <EnergyAudit scores={sample.audit_scores} fixes={sample.audit_fixes} savings={sample.audit_savings} variant="outline" />
    </View>
  );
}
