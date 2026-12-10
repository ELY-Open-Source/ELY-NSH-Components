import { View } from "nsh";
import { GameAudioSettings } from "ely/game";
import { sample } from "../samples/game";

/** 2097 GameAudioSettings: the game's volumes: music, effects, voice and interface on faders with the master beside them, the output device, and a key to play a test sound. */
export function Demo() {
  return (
    <View class="gap-6">
      <GameAudioSettings levels={[-8, -4, 0, -14, -2]} devices={sample.audio_devices} />
      <GameAudioSettings levels={[-20, -6, -2, -30, -6]} devices={sample.audio_devices} device={1} variant="flush" />
    </View>
  );
}
