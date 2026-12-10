import { View } from "nsh";
import { MultistreamTargets } from "ely/video";
import { sample } from "../samples/video";

/** 1492 MultistreamTargets: the platforms the stream goes to: a switch and a state dot for each, and a key to add another. */
export function Demo() {
  return (
    <View class="gap-6">
      <MultistreamTargets targets={sample.platforms} on={[0, 1]} states={[0, 1, 3]} />
      <MultistreamTargets targets={sample.platforms} on={[2]} states={[3, 3, 2]} variant="dot" />
    </View>
  );
}
