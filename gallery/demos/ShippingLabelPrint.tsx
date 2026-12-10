import { View } from "nsh";
import { ShippingLabelPrint } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0693 ShippingLabelPrint: making a shipping label: the carrier service picked, the parcel's weight in a unit that cycles, the label drawn with its tracking bars, printed with a working key. */
export function Demo() {
  return (
    <View class="gap-6">
      <ShippingLabelPrint services={sample.ship_methods} address={sample.address} tracking={sample.tracking} />
      <ShippingLabelPrint services={sample.ship_methods} address={sample.address} tracking={sample.tracking} loading={true} variant="plate" />
    </View>
  );
}
