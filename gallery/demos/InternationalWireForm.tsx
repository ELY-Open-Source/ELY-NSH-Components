import { View } from "nsh";
import { InternationalWireForm } from "ely/banking";
import { sample } from "../samples/banking";

/** 0501 InternationalWireForm: a wire abroad in three steps: who receives it and their bank code, how much in which currency at what rate and fee, then a confirm. */
export function Demo() {
  return (
    <View class="gap-6">
      <InternationalWireForm currencies={sample.currencies} rates={[0.9213, 0.7891, 156.42, 1.3644]} fee={25} />
      <InternationalWireForm currencies={sample.currencies} rates={[0.9213, 0.7891, 156.42, 1.3644]} fee={25} variant="numbered" />
    </View>
  );
}
