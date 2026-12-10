import { View } from "nsh";
import { BillingAlerts } from "ely/saas";
import { sample } from "../samples/saas";

/** 1118 BillingAlerts: warnings about spend: the shares of the budget that trigger one as chips, where they are sent, and who receives them. */
export function Demo() {
  return (
    <View class="gap-6">
      <BillingAlerts budget={2000} currency="USD" channels={sample.alert_channels} />
      <BillingAlerts budget={500} currency="USD" channels={sample.alert_channels} variant="card" />
    </View>
  );
}
