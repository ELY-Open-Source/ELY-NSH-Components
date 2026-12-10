import { View } from "nsh";
import { MotionPresets } from "ely/video";
import { sample } from "../samples/video";

/** 1419 MotionPresets: ready-made moves for a clip as cards with what each does, and how long the move takes. */
export function Demo() {
  return (
    <View class="gap-6">
      <MotionPresets presets={sample.moves} hints={sample.move_hints} seconds={3} />
      <MotionPresets presets={sample.moves} hints={sample.move_hints} seconds={1.5} variant="list" />
    </View>
  );
}
