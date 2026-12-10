import { View } from "nsh";
import { SceneEditor } from "ely/home";
import { sample } from "../samples/home";

/** 1527 SceneEditor: a scene being built: its name, the devices it sets with what each does, and keys to add a device or save. */
export function Demo() {
  return (
    <View class="gap-6">
      <SceneEditor name="Reading" devices={sample.scene_devices} settings={sample.scene_settings} />
      <SceneEditor name="" devices={[]} settings={[]} variant="index" />
    </View>
  );
}
