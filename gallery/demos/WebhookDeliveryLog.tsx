import { View } from "nsh";
import { WebhookDeliveryLog } from "ely/saas";
import { sample } from "../samples/saas";

/** 1129 WebhookDeliveryLog: what was sent to one endpoint: deliveries filtered by outcome with time, event, response code and duration, and the chosen one's payload as a tree with a key to send it again. */
export function Demo() {
  return (
    <View class="gap-6">
      <WebhookDeliveryLog times={sample.hook_times} events={sample.hook_log_events} codes={sample.hook_codes} durations={sample.hook_durations} payloads={sample.hook_payloads} />
      <WebhookDeliveryLog times={sample.hook_times} events={sample.hook_log_events} codes={sample.hook_codes} durations={sample.hook_durations} payloads={sample.hook_payloads} variant="text" />
    </View>
  );
}
