import { View } from "nsh";
import { HudProjection } from "ely/car";
import { sample } from "../samples/car";

/** 1629 HudProjection: what the windscreen shows: the speed, the limit, and the next turn with its distance. */
export function Demo() {
  return (
    <View class="gap-6">
      <HudProjection speed={72} limit="80" turn={sample.hud_turn} distance="400 m" />
      <HudProjection speed={118} limit="120" turn={sample.hud_turn} distance="2.1 km" variant="ruler" />
    </View>
  );
}
