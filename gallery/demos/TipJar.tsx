import { View } from "nsh";
import { TipJar } from "ely/media";
import { sample } from "../samples/media";

/** 2035 TipJar: tipping a creator: set amounts or one typed in, a note to send with it, and a send key naming the sum. */
export function Demo() {
  return (
    <View class="gap-6">
      <TipJar amounts={["$2", "$5", "$10", "$20"]} currency="$" creator={sample.creators[0]} />
      <TipJar amounts={["€3", "€8", "€15"]} currency="€" creator={sample.creators[1]} variant="primary" />
    </View>
  );
}
