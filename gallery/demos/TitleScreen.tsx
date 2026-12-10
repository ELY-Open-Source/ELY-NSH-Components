import { View } from "nsh";
import { TitleScreen } from "ely/game";
import { sample } from "../samples/game";

/** 2090 TitleScreen: the first screen: the key art, the game's wordmark with its tagline, a press-start key, and the build in the corner. */
export function Demo() {
  return (
    <View class="gap-6">
      <TitleScreen art={sample.art} title={sample.game} tagline={sample.game_tagline} build="1.4.0" />
      <TitleScreen art={sample.art} title={sample.game} tagline={sample.game_tagline} build="1.4.0" variant="plate" />
    </View>
  );
}
