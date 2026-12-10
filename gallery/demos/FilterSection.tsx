import { View } from "nsh";
import { FilterSection } from "ely/audio";
import { sample } from "../samples/audio";

/** 1313 FilterSection: the synth's filter: the type and response curve with cutoff and resonance, the envelope amount, and key tracking on or off. */
export function Demo() {
  return (
    <View class="gap-6">
      <FilterSection types={sample.filter_types} values={[0.55, 0.35]} amount={0.4} checked />
      <FilterSection types={sample.filter_types} kind={1} values={[0.3, 0.6]} amount={-0.2} variant="inverse" />
    </View>
  );
}
