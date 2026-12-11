import { View } from "nsh";
import { GasComposition } from "ely/energy";
import { sample } from "../samples/energy";

/** 2407 GasComposition: gas quality: the heating value, Wobbe index and density, and the share of each component in a donut. */
export function Demo() {
  return (
    <View class="gap-6">
      <GasComposition quality={sample.gas_quality} components={sample.gas_components} shares={[92.1, 4.3, 1.1, 0.6, 1.4, 0.5]} />
      <GasComposition quality={sample.gas_quality} components={sample.gas_components} shares={[88.7, 6.2, 2.0, 0.9, 1.6, 0.6]} variant="pie" />
    </View>
  );
}
