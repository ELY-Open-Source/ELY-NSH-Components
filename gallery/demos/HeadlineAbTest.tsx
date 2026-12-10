import { View } from "nsh";
import { HeadlineAbTest } from "ely/media";
import { sample } from "../samples/media";

/** 2058 HeadlineAbTest: two or more headlines run against each other: each with its share of readers, clicks and click rate, the leader marked, the confidence, and a key to keep a winner. */
export function Demo() {
  return (
    <View class="gap-6">
      <HeadlineAbTest headlines={sample.headlines} views={[4210, 4190, 4302]} clicks={[212, 301, 188]} confidence={94} />
      <HeadlineAbTest headlines={sample.headlines} views={[812, 799, 820]} clicks={[40, 41, 39]} confidence={38} variant="cells" />
    </View>
  );
}
