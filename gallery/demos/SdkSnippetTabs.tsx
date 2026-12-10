import { View } from "nsh";
import { SdkSnippetTabs } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1222 SdkSnippetTabs: the same call in each SDK: a switch between languages, the install line, and that language's snippet with a copy key. */
export function Demo() {
  return (
    <View class="gap-6">
      <SdkSnippetTabs languages={sample.sdk_languages} installs={sample.sdk_installs} snippets={sample.sdk_snippets} />
      <SdkSnippetTabs languages={sample.sdk_languages} installs={sample.sdk_installs} snippets={sample.sdk_snippets} variant="bare" />
    </View>
  );
}
