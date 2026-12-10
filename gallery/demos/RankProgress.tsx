import { View } from "nsh";
import { RankProgress } from "ely/game";
import { sample } from "../samples/game";

/** 2143 RankProgress: climbing the ranks: points toward the next division on a bar, the points from the last match, and the recent wins and losses as tags. */
export function Demo() {
  return (
    <View class="gap-6">
      <RankProgress points={72} change={21} next={sample.divisions[0]} results={[1, 1, 0, 1, 0]} />
      <RankProgress points={8} change={-17} next={sample.divisions[1]} results={[0, 0, 1]} variant="cells" />
    </View>
  );
}
