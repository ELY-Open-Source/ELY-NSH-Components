import { View } from "nsh";
import { LoadingScreen } from "ely/game";
import { sample } from "../samples/game";

/** 2094 LoadingScreen: a level loading: the area's art, its name and chapter, a bar of how far it has loaded, and a line about what lies ahead. */
export function Demo() {
  return (
    <View class="gap-6">
      <LoadingScreen art={sample.art} area={sample.areas[0]} chapter={sample.chapters[0]} value={64} note={sample.area_notes[0]} />
      <LoadingScreen art={sample.art} area={sample.areas[1]} chapter={sample.chapters[1]} note={sample.area_notes[1]} variant="scan" />
    </View>
  );
}
