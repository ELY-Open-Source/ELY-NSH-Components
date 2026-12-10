import { View } from "nsh";
import { MarAdministration } from "ely/medical";
import { sample } from "../samples/medical";

/** 0902 MarAdministration: the medication administration record for a shift: each scheduled dose with time, medicine, dose, route and status, a row picked and marked given, held or refused, and the counts of each. */
export function Demo() {
  return (
    <View class="gap-6">
      <MarAdministration rows={sample.mar_rows} />
      <MarAdministration rows={sample.mar_rows} variant="striped" />
    </View>
  );
}
