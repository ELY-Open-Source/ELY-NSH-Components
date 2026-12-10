import { View } from "nsh";
import { QuickScenesBar } from "ely/home";
import { sample } from "../samples/home";

/** 1528 QuickScenesBar: a row of scene keys under a caption, one press each. */
export function Demo() {
  return (
    <View class="gap-6">
      <QuickScenesBar scenes={sample.scenes} />
      <QuickScenesBar scenes={sample.scenes} variant="primary" />
    </View>
  );
}
