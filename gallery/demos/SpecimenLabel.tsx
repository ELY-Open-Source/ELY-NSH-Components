import { View } from "nsh";
import { SpecimenLabel } from "ely/medical";
import { sample } from "../samples/medical";

/** 0875 SpecimenLabel: the label on a specimen tube: the accession number on a screen and as a barcode, the patient, test and collection time on a strip, and a key to print it. */
export function Demo() {
  return (
    <View class="gap-6">
      <SpecimenLabel accession="ACC-7731042" details={sample.specimen_details} />
      <SpecimenLabel accession="ACC-7731043" details={sample.specimen_details} variant="plate" />
    </View>
  );
}
