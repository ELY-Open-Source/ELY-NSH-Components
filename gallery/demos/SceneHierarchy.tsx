import { View } from "nsh";
import { SceneHierarchy } from "ely/game";
import { sample } from "../samples/game";

/** 2170 SceneHierarchy: the scene's objects as an outline: each with its kind and whether it shows, children folded under parents, a filter, and a key to add an object. */
export function Demo() {
  return (
    <View class="gap-6">
      <SceneHierarchy rows={sample.scene_rows} depths={[0, 1, 2, 2, 1, 1]} />
      <SceneHierarchy rows={sample.scene_rows} depths={[0, 1, 2, 2, 1, 1]} variant="outline" />
    </View>
  );
}
