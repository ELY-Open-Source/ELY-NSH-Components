import { View } from "nsh";
import { TopContentTable } from "ely/media";
import { sample } from "../samples/media";

/** 2063 TopContentTable: the most-read stories over a span: rank, title, readers, time read and share of traffic, with a span switch and a sort. */
export function Demo() {
  return (
    <View class="gap-6">
      <TopContentTable rows={sample.top_stories} />
      <TopContentTable rows={sample.top_stories} variant="striped" />
    </View>
  );
}
