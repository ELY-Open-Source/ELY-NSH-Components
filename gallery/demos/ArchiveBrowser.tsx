import { View } from "nsh";
import { ArchiveBrowser } from "ely/video";
import { sample } from "../samples/video";

/** 1440 ArchiveBrowser: projects put away: the month to look in, the projects archived then with date and size, and a key to restore one. */
export function Demo() {
  return (
    <View class="gap-6">
      <ArchiveBrowser month="2026-11" projects={sample.archived} />
      <ArchiveBrowser month="2026" projects={sample.archived} variant="year" />
    </View>
  );
}
