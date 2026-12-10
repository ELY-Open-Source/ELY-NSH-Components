import { View } from "nsh";
import { ReferralInvite } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0671 ReferralInvite: inviting friends: what both sides get, the invite code in a window with a copy key, the friends who joined counted, and a share sheet for the link. */
export function Demo() {
  return (
    <View class="gap-6">
      <ReferralInvite code={sample.invite_code} link={sample.invite_link} joined={3} />
      <ReferralInvite code={sample.invite_code} link={sample.invite_link} joined={3} variant="inline" />
    </View>
  );
}
