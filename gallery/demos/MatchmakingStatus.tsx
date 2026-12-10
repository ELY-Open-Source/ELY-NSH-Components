import { View } from "nsh";
import { MatchmakingStatus } from "ely/game";
import { sample } from "../samples/game";

/** 2131 MatchmakingStatus: searching for a match: a turning mark, the time searched, the usual wait, the mode and region, and a key to stop searching. */
export function Demo() {
  return (
    <View class="gap-6">
      <MatchmakingStatus searched={42} usual="1:30" mode={sample.modes[0]} region={sample.regions[0]} />
      <MatchmakingStatus searched={185} usual="2:10" mode={sample.modes[1]} region={sample.regions[1]} variant="dots" />
    </View>
  );
}
