import { View } from "nsh";
import { BarcodeScanSearch } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0625 BarcodeScanSearch: find a product by its barcode: scanned with the camera or typed, the code drawn back as bars, then searched. */
export function Demo() {
  return (
    <View class="gap-6">
      <BarcodeScanSearch src={sample.camera} found={sample.ean} />
      <BarcodeScanSearch src={sample.camera} found={sample.ean} variant="plate" />
    </View>
  );
}
