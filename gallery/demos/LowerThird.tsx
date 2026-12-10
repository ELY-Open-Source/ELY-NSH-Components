import { View } from "nsh";
import { LowerThird } from "ely/video";

/** 1418 LowerThird: a lower third: the name and role as they show on screen, how it comes in, and how long it stays. */
export function Demo() {
  return (
    <View class="gap-6">
      <LowerThird name="Ines Okafor" role="Harbour master" seconds={5} />
      <LowerThird name="Tomas Reyes" role="Lighthouse keeper" seconds={4} variant="ruler" />
    </View>
  );
}
