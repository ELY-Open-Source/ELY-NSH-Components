import { View } from "nsh";
import { ModelSwitcher } from "ely/ai";
import { sample } from "../samples/ai";

/** 2535 ModelSwitcher: the model picker: a menu of models, and for the one picked its context window, speed and price. */
export function Demo() {
  return (
    <View class="gap-6">
      <ModelSwitcher models={sample.models} contexts={sample.model_contexts} speeds={sample.model_speeds} prices={sample.model_prices} value={0} />
      <ModelSwitcher models={sample.models} contexts={sample.model_contexts} speeds={sample.model_speeds} prices={sample.model_prices} value={2} variant="quiet" />
    </View>
  );
}
