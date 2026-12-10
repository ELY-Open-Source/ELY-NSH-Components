import { View } from "nsh";
import { SpectatorControls } from "ely/game";
import { sample } from "../samples/game";

/** 2146 SpectatorControls: watching a match: the player followed, the camera mode, the replay's transport with its rail, and the playback speed. */
export function Demo() {
  return (
    <View class="gap-6">
      <SpectatorControls players={sample.players} at={312} length={1840} speed={1} />
      <SpectatorControls players={sample.players} at={90} length={1840} speed={2} variant="float" />
    </View>
  );
}
