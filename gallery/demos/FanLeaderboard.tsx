import { View } from "nsh";
import { FanLeaderboard } from "ely/media";
import { sample } from "../samples/media";

/** 2046 FanLeaderboard: the top fans: each with their rank, avatar, name and points, the top three marked, and a span to rank over. */
export function Demo() {
  return (
    <View class="gap-6">
      <FanLeaderboard names={sample.fans} points={[9120, 7400, 6310, 2200, 1800]} />
      <FanLeaderboard names={sample.fans} points={[9120, 7400, 6310, 2200, 1800]} variant="round" />
    </View>
  );
}
