import { View } from "nsh";
import { QualityHold } from "ely/industry";
import { sample } from "../samples/industry";

/** 2254 QualityHold: lots on quality hold: a warning with how many and why, each held lot to choose, and a key held to release the chosen lot. */
export function Demo() {
  return (
    <View class="gap-6">
      <QualityHold lots={sample.held_lots} reasons={sample.hold_reasons} />
      <QualityHold lots={sample.held_lots} reasons={sample.hold_reasons} variant="index" />
    </View>
  );
}
