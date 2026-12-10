import { View } from "nsh";
import { IbanValidator } from "ely/banking";
import { sample } from "../samples/banking";

/** 0502 IbanValidator: an IBAN checked as it is typed: a lamp for the mod-97 check, the country, check digits and bank code read out of it. */
export function Demo() {
  return (
    <View class="gap-6">
      <IbanValidator value={sample.iban} />
      <IbanValidator value="" variant="cells" size="large" />
    </View>
  );
}
