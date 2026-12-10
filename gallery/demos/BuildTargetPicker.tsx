import { View } from "nsh";
import { BuildTargetPicker } from "ely/game";
import { sample } from "../samples/game";

/** 2181 BuildTargetPicker: building the game: the platforms to build for with what each needs, debug or release, and a build key that names how many targets it will make. */
export function Demo() {
  return (
    <View class="gap-6">
      <BuildTargetPicker targets={sample.targets_on} config={1} />
      <BuildTargetPicker config={0} variant="card" />
    </View>
  );
}
