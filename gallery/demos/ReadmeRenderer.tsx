import { View } from "nsh";
import { ReadmeRenderer } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1177 ReadmeRenderer: a README drawn as a page: the headings as a contents rail, then the text with headings, paragraphs, bullet lists and code blocks from its Markdown. */
export function Demo() {
  return (
    <View class="gap-6">
      <ReadmeRenderer source={sample.readme} />
      <ReadmeRenderer source={sample.readme} variant="numbered" />
    </View>
  );
}
