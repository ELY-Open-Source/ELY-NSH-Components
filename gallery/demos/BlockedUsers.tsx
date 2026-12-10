import { View } from "nsh";
import { BlockedUsers } from "ely/social";
import { sample } from "../samples/social";

/** 1899 BlockedUsers: the people you have blocked, each with an unblock key that asks first, and an empty plate when there are none. */
export function Demo() {
  return (
    <View class="gap-6">
      <BlockedUsers names={sample.blocked} dates={sample.blocked_dates} />
      <BlockedUsers names={[]} dates={[]} variant="plain" />
    </View>
  );
}
