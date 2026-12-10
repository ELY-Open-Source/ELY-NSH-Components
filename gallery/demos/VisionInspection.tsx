import { View } from "nsh";
import { VisionInspection } from "ely/industry";

/** 2251 VisionInspection: a vision check: the golden image against the captured one to wipe between, the match score against the threshold, and a pass or fail lamp. */
export function Demo() {
  return (
    <View class="gap-6">
      <VisionInspection golden="asset:/gallery/assets/take1.png" captured="asset:/gallery/assets/take2.png" score={97.2} threshold={95} />
      <VisionInspection golden="asset:/gallery/assets/take3.png" captured="asset:/gallery/assets/take4.png" score={88.4} threshold={95} variant="fade" />
    </View>
  );
}
