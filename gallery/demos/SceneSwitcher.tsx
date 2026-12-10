import { View } from "nsh";
import { SceneSwitcher } from "ely/video";
import { sample } from "../samples/video";

/** 1485 SceneSwitcher: the scenes to put on air, eight to a bank, and keys to cut or fade to the chosen scene. */
export function Demo() {
  return (
    <View class="gap-6">
      <SceneSwitcher scenes={sample.scenes} live={1} />
      <SceneSwitcher scenes={sample.scenes} live={3} variant="bone" />
    </View>
  );
}
