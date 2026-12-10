import { View } from "nsh";
import { SystemStatusCard } from "ely/saas";
import { sample } from "../samples/saas";

/** 1073 SystemStatusCard: whether the product's services are up: a lamp and state word per service, the uptime trace, and a link to the public status page. */
export function Demo() {
  return (
    <View class="gap-6">
      <SystemStatusCard services={sample.services} states={sample.service_states} uptime={sample.uptime} />
      <SystemStatusCard services={sample.services} states={[0, 0, 0, 0]} uptime={sample.uptime} variant="ink" />
    </View>
  );
}
