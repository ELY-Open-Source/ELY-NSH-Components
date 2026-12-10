import { View } from "nsh";
import { CountInToggle } from "ely/audio";
import { sample } from "../samples/audio";

/** 1334 CountInToggle: a count before recording starts: the count-in on or off, how many bars it counts, and a lamp per beat of the count. */
export function Demo() {
  return (
    <View class="gap-6">
      <CountInToggle checked bars={sample.count_bars} chosen={1} beat={2} />
      <CountInToggle bars={sample.count_bars} beat={9} variant="signal" />
    </View>
  );
}
