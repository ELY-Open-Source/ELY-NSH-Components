import { View } from "nsh";
import { IndexAdvisor } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1232 IndexAdvisor: indexes worth adding: how many suggestions and the time they would save, and a card per suggestion with the table and columns, why, the gain, the statement, and a key to create it. */
export function Demo() {
  return (
    <View class="gap-6">
      <IndexAdvisor targets={sample.index_targets} reasons={sample.index_reasons} gains={sample.index_gains} statements={sample.index_statements} />
      <IndexAdvisor targets={sample.index_targets} reasons={sample.index_reasons} gains={sample.index_gains} statements={sample.index_statements} variant="rail" />
    </View>
  );
}
