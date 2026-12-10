import { View } from "nsh";
import { AsnCheckIn } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0725 AsnCheckIn: checking a delivery against its notice: expected and received per line in an editable sheet, the share received as a bar, the shortfall called out, confirmed with a key. */
export function Demo() {
  return (
    <View class="gap-6">
      <AsnCheckIn rows={sample.asn_lines} />
      <AsnCheckIn rows={sample.asn_lines} variant="sheet" />
    </View>
  );
}
