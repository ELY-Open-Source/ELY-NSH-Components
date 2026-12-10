import { View } from "nsh";
import { SpritePreview } from "ely/game";
import { sample } from "../samples/game";

/** 2168 SpritePreview: a sprite's animation: the current frame, the frame number on a slider, play and stop keys, the frame rate, and the previous frame ghosted behind. */
export function Demo() {
  return (
    <View class="gap-6">
      <SpritePreview frames={sample.sprite_frames} fps={12} />
      <SpritePreview frames={sample.sprite_frames} fps={8} playing variant="frame" />
    </View>
  );
}
