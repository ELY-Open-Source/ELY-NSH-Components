import { View } from "nsh";
import { ShipmentDocuments } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0714 ShipmentDocuments: the papers that travel with a shipment as a file list that opens each, a drop plate to add more and a key to download them all. */
export function Demo() {
  return (
    <View class="gap-6">
      <ShipmentDocuments files={sample.documents} sizes={[48211, 120400, 9300]} dates={sample.document_dates} />
      <ShipmentDocuments files={sample.documents} sizes={[48211, 120400, 9300]} dates={sample.document_dates} variant="compact" />
    </View>
  );
}
