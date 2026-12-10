import { View } from "nsh";
import { ProfileTabs } from "ely/social";
import { sample } from "../samples/social";

/** 1885 ProfileTabs: the sections of a profile as tabs, each with its count, the current one marked, and the arrow keys stepping them. */
export function Demo() {
  return (
    <View class="gap-6">
      <ProfileTabs tabs={sample.profile_tabs} counts={[128, 34, 902]} current={0} />
      <ProfileTabs tabs={sample.profile_tabs} counts={[128, 34, 902]} current={1} variant="block" />
    </View>
  );
}
