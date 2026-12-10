import { View } from "nsh";
import { SeasonPass } from "ely/game";
import { sample } from "../samples/game";

/** 2144 SeasonPass: the season: its name and the time left, the pass level with experience toward the next, this week's challenges with their progress, and a key to get the premium pass. */
export function Demo() {
  return (
    <View class="gap-6">
      <SeasonPass season={sample.seasons[0]} ends={Date.now() + 1000 * 60 * 60 * 24 * 18} level={34} xp={46} challenges={sample.challenges} progress={sample.challenge_progress} />
      <SeasonPass season={sample.seasons[1]} ends={Date.now() + 1000 * 60 * 60 * 30} level={92} xp={80} challenges={sample.challenges} progress={sample.challenge_progress} premium variant="inline" />
    </View>
  );
}
