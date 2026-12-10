import { View } from "nsh";
import { DailyRewards } from "ely/game";
import { sample } from "../samples/game";

/** 2156 DailyRewards: a week of daily rewards: each day's reward, the days claimed checked, today's waiting to be claimed, and the streak so far. */
export function Demo() {
  return (
    <View class="gap-6">
      <DailyRewards rewards={sample.daily} claimed={3} today={3} />
      <DailyRewards rewards={sample.daily} claimed={6} today={6} variant="solid" />
    </View>
  );
}
