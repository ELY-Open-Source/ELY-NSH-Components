import { View } from "nsh";
import { OAuthConnectFlow } from "ely/saas";
import { sample } from "../samples/saas";

/** 1127 OAuthConnectFlow: granting an app access: the scopes it asks for ticked by the user, a wait while the provider answers, then connected or the reason it failed with a retry. */
export function Demo() {
  return (
    <View class="gap-6">
      <OAuthConnectFlow app={sample.apps[0]} scopes={sample.app_scopes} stage={0} error="" />
      <OAuthConnectFlow app={sample.apps[1]} scopes={sample.app_scopes} stage={3} error={sample.oauth_error} variant="numbered" />
    </View>
  );
}
