import { View } from "nsh";
import { ArchiveSearch } from "ely/media";
import { sample } from "../samples/media";

/** 2068 ArchiveSearch: searching past coverage: a query, a date span, filters by section and kind, the hits with date and section, and how many were found. */
export function Demo() {
  return (
    <View class="gap-6">
      <ArchiveSearch hits={sample.archive_hits} notes={sample.archive_notes} />
      <ArchiveSearch hits={[]} notes={[]} variant="index" />
    </View>
  );
}
