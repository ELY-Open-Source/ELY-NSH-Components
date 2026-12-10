import { View } from "nsh";
import { ProfileVisitors } from "ely/social";
import { sample } from "../samples/social";

/** 1895 ProfileVisitors: who has looked at a profile: this week's visits with their change and trace, then the recent visitors with when they came. */
export function Demo() {
  return (
    <View class="gap-6">
      <ProfileVisitors visits="48" delta="+12%" trend={[3, 5, 4, 9, 7, 11, 9]} names={sample.people} times={sample.comment_times} />
      <ProfileVisitors visits="7" delta="-30%" trend={[2, 1, 1, 0, 1, 2, 0]} names={[]} times={[]} variant="ink" />
    </View>
  );
}
