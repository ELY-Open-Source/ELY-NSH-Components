import { View } from "nsh";
import { InviteRewardCard } from "ely/finance";
import { sample } from "../samples/finance";

/** 0470 InviteRewardCard: a referral: the invite code as a QR and a copy key, friends joined and rewards earned in a strip, sharing one press away. */
export function Demo() {
  return (
    <View class="gap-6">
      <InviteRewardCard code={sample.invite_code} link={sample.invite_link} figures={sample.invite_figures} />
      <InviteRewardCard code={sample.invite_code} link={sample.invite_link} figures={sample.invite_figures} variant="accent" />
    </View>
  );
}
