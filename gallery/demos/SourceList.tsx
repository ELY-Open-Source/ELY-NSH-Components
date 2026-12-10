import { View } from "nsh";
import { SourceList } from "ely/video";
import { sample } from "../samples/video";

/** 1486 SourceList: the sources in the scene with their kind, ticked while they show, and keys to add or remove one. */
export function Demo() {
  return (
    <View class="gap-6">
      <SourceList sources={sample.sources} kinds={sample.source_kinds} shown={sample.sources_shown} />
      <SourceList sources={sample.sources} kinds={sample.source_kinds} shown={sample.sources_shown} variant="card" />
    </View>
  );
}
