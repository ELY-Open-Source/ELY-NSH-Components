import { View } from "nsh";
import { WebhookTrigger } from "ely/ai";
import { sample } from "../samples/ai";

/** 2616 WebhookTrigger: starting a workflow from a webhook: the address to call with a key to copy it, the signing secret, the recent calls with status and time, and a key to send a test call. */
export function Demo() {
  return (
    <View class="gap-6">
      <WebhookTrigger url={sample.hook_url} secret={sample.hook_secret} rows={sample.hook_rows} />
      <WebhookTrigger url={sample.hook_url} secret={sample.hook_secret} rows={sample.hook_rows} variant="striped" />
    </View>
  );
}
