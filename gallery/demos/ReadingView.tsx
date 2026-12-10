import { View } from "nsh";
import { ReadingView } from "ely/education";
import { sample } from "../samples/education";

/** 0938 ReadingView: a reading, one section at a time: its contents down the side, the section's heading and text, a page or card look for the text, and keys to turn the page. */
export function Demo() {
  return (
    <View class="gap-6">
      <ReadingView title={sample.reading_title} headings={sample.reading_headings} bodies={sample.reading_bodies} />
      <ReadingView title={sample.reading_title} headings={sample.reading_headings} bodies={sample.reading_bodies} variant="numbered" />
    </View>
  );
}
