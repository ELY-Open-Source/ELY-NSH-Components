import { View } from "nsh";
import { ArtifactPreview } from "ely/ai";
import { sample } from "../samples/ai";

/** 2540 ArtifactPreview: a file the agent made: its title and version, a switch between the rendered preview and its source, and a key to download it. */
export function Demo() {
  return (
    <View class="gap-6">
      <ArtifactPreview title={sample.artifact_title} version="v3" src={sample.artifact_src} code={sample.artifact_code} file="fares.svg" />
      <ArtifactPreview title={sample.artifact_title} version="v4" src={sample.artifact_src} code={sample.artifact_code} file="fares.svg" variant="plate" />
    </View>
  );
}
