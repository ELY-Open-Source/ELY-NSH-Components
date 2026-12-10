import { View } from "nsh";
import { CancelSubscriptionFlow } from "ely/saas";
import { sample } from "../samples/saas";

/** 1107 CancelSubscriptionFlow: cancelling a subscription in steps: why, an offer to stay, then a note to the team and a key held down to cancel at the period's end. */
export function Demo() {
  return (
    <View class="gap-6">
      <CancelSubscriptionFlow reasons={sample.cancel_reasons} offer={sample.retention_offer} ends={sample.renew_date} />
      <CancelSubscriptionFlow reasons={sample.cancel_reasons} offer={sample.retention_offer} ends={sample.renew_date} variant="numbered" />
    </View>
  );
}
