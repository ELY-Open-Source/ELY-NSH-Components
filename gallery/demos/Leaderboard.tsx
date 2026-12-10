import { View } from "nsh";
import { Leaderboard } from "ely/education";
import { sample } from "../samples/education";

/** 1030 Leaderboard: who earned the most points: a switch between this week, this month and all time, the ranks with names and points, and the learner's own rank shown even when off the list. */
export function Demo() {
  return (
    <View class="gap-6">
      <Leaderboard names={sample.board_names} points={sample.board_points} mine={sample.board_mine} />
      <Leaderboard names={sample.board_names} points={sample.board_points} mine={sample.board_mine} variant="rows" />
    </View>
  );
}
