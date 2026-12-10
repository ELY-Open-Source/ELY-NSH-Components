import { View } from "nsh";
import { XpProgress } from "ely/education";
import { sample } from "../samples/education";

/** 1029 XpProgress: points toward the next level: the level reached, the points into it against what the next level needs on a lamp bar, and the latest points earned and what for. */
export function Demo() {
  return (
    <View class="gap-6">
      <XpProgress level={7} xp={340} next={500} gains={sample.xp_gains} reasons={sample.xp_reasons} />
      <XpProgress level={12} xp={90} next={800} gains={sample.xp_gains} reasons={sample.xp_reasons} variant="dot" />
    </View>
  );
}
