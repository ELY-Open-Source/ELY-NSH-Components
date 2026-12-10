import { View } from "nsh";
import { ArtifactList } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1183 ArtifactList: what a run produced: the files with size and age, keys to download or delete each, how long they are kept, and a key to download them all. */
export function Demo() {
  return (
    <View class="gap-6">
      <ArtifactList files={sample.artifacts} sizes={sample.artifact_sizes} ages={sample.artifact_ages} days={30} />
      <ArtifactList files={sample.artifacts} sizes={sample.artifact_sizes} ages={sample.artifact_ages} days={7} variant="compact" />
    </View>
  );
}
