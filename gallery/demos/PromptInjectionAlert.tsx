import { View } from "nsh";
import { PromptInjectionAlert } from "ely/ai";
import { sample } from "../samples/ai";

/** 2634 PromptInjectionAlert: a prompt injection caught: the alert, the text it came in with the injected words marked, where it came from and what was done, and keys to allow once or block the source. */
export function Demo() {
  return (
    <View class="gap-6">
      <PromptInjectionAlert text={sample.inj_text} phrase={sample.inj_phrase} facts={sample.inj_facts} />
      <PromptInjectionAlert text={sample.inj_text} phrase={sample.inj_phrase} facts={sample.inj_facts} variant="underline" />
    </View>
  );
}
