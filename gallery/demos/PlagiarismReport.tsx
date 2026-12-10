import { View } from "nsh";
import { PlagiarismReport } from "ely/education";
import { sample } from "../samples/education";

/** 0985 PlagiarismReport: how much of a piece matches other sources: the overall match on a meter, the sources with their share as bars, and the text with the matched passage marked when a source is chosen. */
export function Demo() {
  return (
    <View class="gap-6">
      <PlagiarismReport overall={14} sources={sample.match_sources} shares={sample.match_shares} text={sample.match_text} passages={sample.match_passages} />
      <PlagiarismReport overall={14} sources={sample.match_sources} shares={sample.match_shares} text={sample.match_text} passages={sample.match_passages} variant="underline" />
    </View>
  );
}
