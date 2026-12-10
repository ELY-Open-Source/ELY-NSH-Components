import { View } from "nsh";
import { EmbedBuilder } from "ely/media";
import { sample } from "../samples/media";

/** 2064 EmbedBuilder: making embed code for a story or clip: the width, whether it autoplays and starts muted, the code it makes, and a copy key. */
export function Demo() {
  return (
    <View class="gap-6">
      <EmbedBuilder url={sample.embed_url} />
      <EmbedBuilder url={sample.embed_url} variant="bare" />
    </View>
  );
}
