import { View } from "nsh";
import { WhatsNewPopover } from "ely/saas";
import { sample } from "../samples/saas";

/** 1142 WhatsNewPopover: news since the last visit: a key with a count of unseen items that opens a pane of the latest changes with their dates, marks them seen, and links to the full list. */
export function Demo() {
  return (
    <View class="gap-6">
      <WhatsNewPopover titles={sample.changes} dates={sample.change_dates} unseen={3} />
      <WhatsNewPopover titles={sample.changes} dates={sample.change_dates} unseen={0} variant="ink" />
    </View>
  );
}
