import { View } from "nsh";
import { BossHealthBar } from "ely/game";
import { sample } from "../samples/game";

/** 2084 BossHealthBar: a boss fight's bar across the screen: the boss's name and title, its health in cells broken at each phase, and the phase reached. */
export function Demo() {
  return (
    <View class="gap-6">
      <BossHealthBar boss={sample.bosses[0]} title={sample.boss_titles[0]} value={72} phases={3} />
      <BossHealthBar boss={sample.bosses[1]} title={sample.boss_titles[1]} value={18} phases={2} variant="fill" />
    </View>
  );
}
