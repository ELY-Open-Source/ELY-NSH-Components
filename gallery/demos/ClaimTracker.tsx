import { View } from "nsh";
import { ClaimTracker } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0805 ClaimTracker: a claim's progress as stops from filed to paid, claimed, approved and paid amounts as readings, and the messages with the carrier listed. */
export function Demo() {
  return (
    <View class="gap-6">
      <ClaimTracker claim={sample.claim} stage={1} values={sample.claim_values} messages={sample.claim_messages} senders={sample.claim_senders} />
      <ClaimTracker claim={sample.claim} stage={3} values={sample.claim_values} messages={sample.claim_messages} senders={sample.claim_senders} variant="numbered" />
    </View>
  );
}
