import { View } from "nsh";
import { ControllerLayout } from "ely/game";
import { sample } from "../samples/game";

/** 2099 ControllerLayout: what each controller button does under the chosen scheme, the schemes to pick from, and the stick sensitivity. */
export function Demo() {
  return (
    <View class="gap-6">
      <ControllerLayout schemes={sample.schemes} actions={sample.scheme_actions} sensitivity={6} />
      <ControllerLayout schemes={sample.schemes} actions={sample.scheme_actions} value={1} sensitivity={3} variant="cells" />
    </View>
  );
}
