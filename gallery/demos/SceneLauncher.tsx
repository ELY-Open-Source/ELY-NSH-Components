import { View } from "nsh";
import { SceneLauncher } from "ely/audio";
import { sample } from "../samples/audio";

/** 1287 SceneLauncher: the scene column of a session: a key per scene with its tempo and signature, a lamp on the scene playing, and a key to stop all. */
export function Demo() {
  return (
    <View class="gap-6">
      <SceneLauncher scenes={sample.scene_names} tempos={sample.scene_tempos} meters={sample.scene_meters} playing={1} />
      <SceneLauncher scenes={sample.scene_names} tempos={sample.scene_tempos} meters={sample.scene_meters} variant="primary" />
    </View>
  );
}
