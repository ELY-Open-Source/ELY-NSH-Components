import { View } from "nsh";
import { ScrapReporting } from "ely/industry";
import { sample } from "../samples/industry";

/** 2236 ScrapReporting: logging scrap: the order, why it was scrapped, how many, a photo of it, and a key to report it. */
export function Demo() {
  return (
    <View class="gap-6">
      <ScrapReporting order="WO-881" reasons={sample.scrap_reasons} />
      <ScrapReporting order="WO-882" reasons={sample.scrap_reasons} variant="card" />
    </View>
  );
}
