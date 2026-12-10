import { View } from "nsh";
import { StoreSettingsPanel } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0702 StoreSettingsPanel: the shop's settings in sections: its name edited in place and its currency, taxes shown in prices, and which emails it sends; saved as one. */
export function Demo() {
  return (
    <View class="gap-6">
      <StoreSettingsPanel name={sample.brand} currencies={sample.currencies} />
      <StoreSettingsPanel name={sample.brand} currencies={sample.currencies} variant="card" />
    </View>
  );
}
