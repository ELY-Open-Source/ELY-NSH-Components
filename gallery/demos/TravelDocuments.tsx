import { View } from "nsh";
import { TravelDocuments } from "ely/travel";
import { sample } from "../samples/travel";

/** 1828 TravelDocuments: the trip's papers: passports, visas and tickets as files with their size and date, a warning when one runs out soon, and a key to add one. */
export function Demo() {
  return (
    <View class="gap-6">
      <TravelDocuments files={sample.documents} sizes={sample.document_sizes} modified={sample.document_dates} warning={sample.document_warning} />
      <TravelDocuments files={sample.documents} sizes={sample.document_sizes} modified={sample.document_dates} variant="compact" />
    </View>
  );
}
