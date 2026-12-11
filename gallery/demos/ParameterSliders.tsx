import { View } from "nsh";
import { ParameterSliders } from "ely/ai";

/** 2586 ParameterSliders: the sampling settings: temperature, top p, the most tokens and the repeat penalty each on a slider, and a key to put them back. */
export function Demo() {
  return (
    <View class="gap-6">
      <ParameterSliders temperature={0.7} top={0.9} tokens={2048} penalty={0} />
      <ParameterSliders temperature={1.2} top={0.95} tokens={4096} penalty={0.4} variant="steps" />
    </View>
  );
}
