import { View } from "nsh";
import { ShipmentNotes } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0720 ShipmentNotes: notes on a shipment as a list with who wrote each and when, handling flags as chips, and a box to add a note. */
export function Demo() {
  return (
    <View class="gap-6">
      <ShipmentNotes notes={sample.notes} authors={sample.note_authors} flags={sample.flags} />
      <ShipmentNotes notes={sample.notes} authors={sample.note_authors} flags={sample.flags} variant="accent" />
    </View>
  );
}
