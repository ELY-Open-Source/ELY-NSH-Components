import { View } from "nsh";
import { CommunityRules } from "ely/social";
import { sample } from "../samples/social";

/** 1911 CommunityRules: a community's rules to read before joining, in a scroll box with a read gauge; agree wakes once they are read to the end. */
export function Demo() {
  return (
    <View class="gap-6">
      <CommunityRules rules={sample.rules} />
      <CommunityRules rules={sample.rules} variant="ink" />
    </View>
  );
}
