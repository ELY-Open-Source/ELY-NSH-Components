import { View } from "nsh";
import { ScimProvisioning } from "ely/saas";
import { sample } from "../samples/saas";

/** 1092 ScimProvisioning: automatic user sync from an identity provider: a switch to turn it on, the endpoint and token to paste into the provider, and the latest sync lines. */
export function Demo() {
  return (
    <View class="gap-6">
      <ScimProvisioning endpoint={sample.scim_url} token={sample.token} lines={sample.sync_lines} />
      <ScimProvisioning endpoint={sample.scim_url} token={sample.token} lines={sample.sync_lines} variant="bare" />
    </View>
  );
}
