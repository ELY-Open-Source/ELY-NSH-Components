import { View } from "nsh";
import { PolicyQa } from "ely/gov";
import { sample } from "../samples/gov";

/** 2427 PolicyQa: asking about a policy: the questions and answers so far, suggested questions to ask in one press, and a box to ask another. */
export function Demo() {
  return (
    <View class="gap-6">
      <PolicyQa authors={sample.qa_authors} messages={sample.qa_messages} times={sample.qa_times} me="You" suggestions={sample.qa_suggestions} />
      <PolicyQa authors={sample.qa_authors} messages={sample.qa_messages} times={sample.qa_times} me="You" suggestions={sample.qa_suggestions} variant="log" />
    </View>
  );
}
