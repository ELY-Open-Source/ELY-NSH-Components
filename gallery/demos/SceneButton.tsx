import { View } from "nsh";
import { SceneButton } from "ely/home";

/** 1526 SceneButton: one scene on a key with a play glyph, and a note on what it sets. */
export function Demo() {
  return (
    <View class="gap-6">
      <SceneButton name="Movie night" detail="Dims lounge to 20%, closes blinds" />
      <SceneButton name="Good morning" detail="Opens blinds, starts the kettle" variant="primary" />
    </View>
  );
}
