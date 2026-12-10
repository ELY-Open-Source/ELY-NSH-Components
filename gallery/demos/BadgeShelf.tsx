import { View } from "nsh";
import { BadgeShelf } from "ely/education";
import { sample } from "../samples/education";

/** 1031 BadgeShelf: badges a learner can earn: the earned count, each badge as a key lit when earned, and for the badge chosen what it is for and how close the learner is. */
export function Demo() {
  return (
    <View class="gap-6">
      <BadgeShelf badges={sample.badges} earned={[0, 1, 4]} rules={sample.badge_rules} progress={sample.badge_progress} />
      <BadgeShelf badges={sample.badges} earned={[0]} rules={sample.badge_rules} progress={sample.badge_progress} variant="ink" />
    </View>
  );
}
