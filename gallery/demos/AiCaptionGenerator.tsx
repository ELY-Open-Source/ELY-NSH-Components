import { View } from "nsh";
import { AiCaptionGenerator } from "ely/media";
import { sample } from "../samples/media";

/** 2029 AiCaptionGenerator: drafting a caption with help: a tone to write in, a generate key that spins while it works, the drafts to choose from, and a copy key for the chosen one. */
export function Demo() {
  return (
    <View class="gap-6">
      <AiCaptionGenerator drafts={sample.drafts} />
      <AiCaptionGenerator drafts={sample.drafts} loading={true} variant="accent" />
    </View>
  );
}
