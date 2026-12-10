import { View } from "nsh";
import { WebhookManager } from "ely/saas";
import { sample } from "../samples/saas";

/** 1128 WebhookManager: where a workspace sends events: endpoints in a table with how many events each takes and whether it is delivering, and a form to add one by address and events. */
export function Demo() {
  return (
    <View class="gap-6">
      <WebhookManager urls={sample.hook_urls} events={sample.hook_events} states={sample.hook_states} kinds={sample.hook_kinds} />
      <WebhookManager urls={sample.hook_urls} events={sample.hook_events} states={sample.hook_states} kinds={sample.hook_kinds} variant="ledger" />
    </View>
  );
}
