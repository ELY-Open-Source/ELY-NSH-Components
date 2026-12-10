import { View } from "nsh";
import { MultiPieceShipment } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0713 MultiPieceShipment: one shipment in several pieces: how many have arrived on a ring, and each piece in a table of number, weight and status that opens it. */
export function Demo() {
  return (
    <View class="gap-6">
      <MultiPieceShipment rows={sample.pieces} delivered={2} />
      <MultiPieceShipment rows={sample.pieces} delivered={3} variant="segments" />
    </View>
  );
}
