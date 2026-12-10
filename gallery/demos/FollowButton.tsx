import { View } from "nsh";
import { FollowButton } from "ely/social";

/** 1883 FollowButton: a follow key: follow, or requested for a private account; once following it asks before it unfollows. */
export function Demo() {
  return (
    <View class="gap-6">
      <FollowButton state={0} private={false} />
      <FollowButton state={1} private={false} variant="accent" size="large" />
    </View>
  );
}
