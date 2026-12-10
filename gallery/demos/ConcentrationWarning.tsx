import { View } from "nsh";
import { ConcentrationWarning } from "ely/finance";
import { sample } from "../samples/finance";

/** 0443 ConcentrationWarning: a concentration breach: the warning banner, the heaviest positions as tiles and the cap against the largest weight. */
export function Demo() {
  return (
    <View class="gap-6">
      <ConcentrationWarning positions={sample.heavy} weights={[27.5, 14.2, 9.8, 7.1, 6.3]} cap={20} />
      <ConcentrationWarning positions={sample.heavy} weights={[27.5, 14.2, 9.8, 7.1, 6.3]} cap={20} variant="outline" />
    </View>
  );
}
