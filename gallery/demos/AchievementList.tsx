import { View } from "nsh";
import { AchievementList } from "ely/game";
import { sample } from "../samples/game";

/** 2124 AchievementList: achievements: a filter for all, earned and still to earn, each one with how far along it is and how rare it is among players. */
export function Demo() {
  return (
    <View class="gap-6">
      <AchievementList names={sample.achievements} goals={sample.achievement_goals} progress={[100, 64, 100, 12]} rarity={[48.2, 9.5, 2.1, 0.8]} />
      <AchievementList names={sample.achievements} goals={sample.achievement_goals} progress={[100, 30, 80, 0]} rarity={[48.2, 9.5, 2.1, 0.8]} variant="cells" />
    </View>
  );
}
