import { View } from "nsh";
import { InviteLink } from "ely/social";
import { sample } from "../samples/social";

/** 1913 InviteLink: a group's invite link: the link with its copy key, how long it lasts, how many times it may be used, and a reset that asks first. */
export function Demo() {
  return (
    <View class="gap-6">
      <InviteLink link={sample.invite_url} uses={12} />
      <InviteLink link={sample.invite_url} uses={0} variant="ruler" />
    </View>
  );
}
