import { View } from "nsh";
import { DeliverySpec } from "ely/video";
import { sample } from "../samples/video";

/** 1474 DeliverySpec: what the master must be: the outlet, the container, codec, picture, sound and loudness, and a note on what gets turned back. */
export function Demo() {
  return (
    <View class="gap-6">
      <DeliverySpec outlet="Northline TV" specs={sample.delivery_specs} note={sample.delivery_note} />
      <DeliverySpec outlet="Streamhouse" specs={sample.delivery_specs} note={sample.delivery_note} variant="cells" />
    </View>
  );
}
