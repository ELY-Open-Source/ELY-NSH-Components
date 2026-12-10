import { View } from "nsh";
import { NeighborDelivery } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0795 NeighborDelivery: leaving a parcel with a neighbour: their name and house number, a switch to tell the recipient, handed over once both are filled. */
export function Demo() {
  return (
    <View class="gap-6">
      <NeighborDelivery recipient={sample.recipient} />
      <NeighborDelivery recipient={sample.recipient} variant="dot" />
    </View>
  );
}
