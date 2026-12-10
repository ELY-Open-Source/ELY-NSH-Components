import { View } from "nsh";
import { SlaComplianceCard } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0806 SlaComplianceCard: how a customer's service levels are being met: overall compliance on a ring, a lamp lit while any is breached, each SLA's target and actual, and the recent trend. */
export function Demo() {
  return (
    <View class="gap-6">
      <SlaComplianceCard customer={sample.customer} compliance={97.2} slas={sample.slas} results={sample.sla_results} breached={false} trend={sample.sla_trend} />
      <SlaComplianceCard customer={sample.customer} compliance={88.4} slas={sample.slas} results={sample.sla_results} breached={true} trend={sample.sla_trend} variant="segments" />
    </View>
  );
}
