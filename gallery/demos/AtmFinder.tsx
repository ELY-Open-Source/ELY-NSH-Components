import { View } from "nsh";
import { AtmFinder } from "ely/banking";
import { sample } from "../samples/banking";

/** 0586 AtmFinder: cash machines around you plotted by bearing and distance, narrowed to fee-free or deposit-taking, the nearest listed. */
export function Demo() {
  return (
    <View class="gap-6">
      <AtmFinder names={sample.atms} points={[[0.4, 0.3], [-1.2, 0.8], [2.1, -1.4], [-0.6, -2.2]]} flags={[3, 1, 2, 0]} />
      <AtmFinder names={sample.atms} points={[[0.4, 0.3], [-1.2, 0.8], [2.1, -1.4], [-0.6, -2.2]]} flags={[3, 1, 2, 0]} variant="bubble" />
    </View>
  );
}
