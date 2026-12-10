import { View } from "nsh";
import { EventJournal } from "ely/industry";
import { sample } from "../samples/industry";

/** 2267 EventJournal: the event journal: a search over it, and each event line coloured by level, following the newest until paused. */
export function Demo() {
  return (
    <View class="gap-6">
      <EventJournal lines={sample.journal} />
      <EventJournal lines={sample.journal} variant="bare" />
    </View>
  );
}
