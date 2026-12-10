import { View } from "nsh";
import { AiTutorPanel } from "ely/education";
import { sample } from "../samples/education";

/** 1044 AiTutorPanel: a tutor that answers questions about the lesson: the topic, the conversation, suggested questions to tap, a switch that keeps answers to hints, and a box to ask. */
export function Demo() {
  return (
    <View class="gap-6">
      <AiTutorPanel topic={sample.lessons[3]} authors={sample.tutor_authors} messages={sample.tutor_messages} times={sample.tutor_times} me={sample.chat_me} />
      <AiTutorPanel topic={sample.lessons[3]} authors={sample.tutor_authors} messages={sample.tutor_messages} times={sample.tutor_times} me={sample.chat_me} variant="log" />
    </View>
  );
}
