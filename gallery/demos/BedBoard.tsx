import { View } from "nsh";
import { BedBoard } from "ely/medical";
import { sample } from "../samples/medical";

/** 0863 BedBoard: a ward's beds at a glance: how many are taken, free or being cleaned, and each bed as a tile with its patient and state. */
export function Demo() {
  return (
    <View class="gap-6">
      <BedBoard beds={sample.beds} patients={sample.bed_patients} states={[0, 0, 1, 2, 0, 3, 1, 0]} />
      <BedBoard beds={sample.beds} patients={sample.bed_patients} states={[0, 0, 1, 2, 0, 3, 1, 0]} variant="masonry" />
    </View>
  );
}
