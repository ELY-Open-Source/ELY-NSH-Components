import { View } from "nsh";
import { PresenceIndicator } from "ely/home";
import { sample } from "../samples/home";

/** 1534 PresenceIndicator: who is home: each person's face with a home or away dot, and a tag with how many are in. */
export function Demo() {
  return (
    <View class="gap-6">
      <PresenceIndicator names={sample.members} statuses={sample.member_statuses} />
      <PresenceIndicator names={sample.members} statuses={sample.member_statuses} variant="roster" />
    </View>
  );
}
