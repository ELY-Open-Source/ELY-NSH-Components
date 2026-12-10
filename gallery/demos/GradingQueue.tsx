import { View } from "nsh";
import { GradingQueue } from "ely/education";
import { sample } from "../samples/education";

/** 0995 GradingQueue: the work waiting to be marked: tabs for to mark, marked and late with their counts, the submissions in the tab with who and when, the share marked, and a key to start on the next one. */
export function Demo() {
  return (
    <View class="gap-6">
      <GradingQueue names={sample.queue_names} works={sample.queue_works} states={sample.queue_states} />
      <GradingQueue names={sample.queue_names} works={sample.queue_works} states={sample.queue_states} variant="open" />
    </View>
  );
}
