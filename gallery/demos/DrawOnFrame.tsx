import { View } from "nsh";
import { DrawOnFrame } from "ely/video";

/** 1465 DrawOnFrame: drawing on a paused frame to show a note: the board with its tools and a key to attach the drawing to a comment. */
export function Demo() {
  return (
    <View class="gap-6">
      <DrawOnFrame note="Lift the sky here" />
      <DrawOnFrame note="" variant="ruled" />
    </View>
  );
}
